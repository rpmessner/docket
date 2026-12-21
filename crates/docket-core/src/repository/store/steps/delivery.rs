use super::{
    DeliveryError, Deserialize, Notice, OwnerStep, Path, Records, Repository, RepositoryError,
    Serialize, Steps, decode, directory, invalid, io, read,
};

docket_fsm::machine! {
    states { New, Sending, Delivered, Failed, Uncertain, Cleared }
    events { Start, Success, Failure, Ambiguous, Resend, Clear }
    effects { Paste }
    refusals { Keep }
    transitions {
        New + Start => Sending / [Paste];
        Sending + Success => Delivered;
        Sending + Failure => Failed;
        Sending + Ambiguous => Uncertain;
        Failed + Resend => Sending / [Paste];
        Failed + Clear => Cleared;
    }
    refuse {
        Sending | Delivered | Failed | Uncertain | Cleared + Start => Keep;
        New | Delivered | Failed | Uncertain | Cleared + Success => Keep;
        New | Delivered | Failed | Uncertain | Cleared + Failure => Keep;
        New | Delivered | Failed | Uncertain | Cleared + Ambiguous => Keep;
        New | Sending | Delivered | Uncertain | Cleared + Resend => Keep;
        New | Sending | Delivered | Uncertain | Cleared + Clear => Keep;
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "State", rename_all = "snake_case")]
enum Stored {
    New,
    Sending,
    Delivered,
    Failed,
    Uncertain,
    Cleared,
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    id: String,
    attempt: u64,
    #[serde(with = "Stored")]
    pub state: State,
    pub address: Option<String>,
}

// The existing step watcher sees these sidecars; only .json files are steps.
fn load(dir: &Path, id: &str) -> Result<Option<Delivery>, RepositoryError> {
    let path = dir.join(format!("{id}.receipt"));
    if !path.is_symlink() && !path.try_exists().map_err(|e| io(&path, e))? {
        return Ok(None);
    }
    let record: Delivery =
        serde_json::from_str(&read(&path)?).map_err(|e| invalid(&path, e.to_string()))?;
    if record.id != id || record.state == State::New || record.attempt == 0 {
        return Err(invalid(&path, "invalid step receipt"));
    }
    Ok(Some(record))
}

fn advance(
    root: &Path,
    id: &str,
    expected: Option<&Delivery>,
    event: Event,
    address: Option<&str>,
) -> Result<Delivery, RepositoryError> {
    Repository::with_common_store_lock(root, |store| {
        let dir = store.join(crate::store_paths::STEPS);
        directory(&dir)?;
        let path = dir.join(format!("{id}.receipt"));
        let old = load(&dir, id)?;
        if old.as_ref() != expected {
            return Err(invalid(&path, "step receipt changed"));
        }
        let mut record = old.unwrap_or_else(|| Delivery {
            id: id.into(),
            state: State::New,
            attempt: 0,
            address: None,
        });
        let next = step(record.state, event)
            .map_err(|Refused::Keep| invalid(&path, "step result is not retryable"))?;
        if next.effects.contains(&Effect::Paste) {
            record.attempt = record
                .attempt
                .checked_add(1)
                .ok_or_else(|| invalid(&path, "too many attempts"))?;
            record.address = address.map(str::to_owned);
        }
        record.state = next.to;
        let text = serde_json::to_string(&record).map_err(|e| invalid(&path, e.to_string()))?;
        Repository::publish(
            &path,
            &text,
            expected.is_some(),
            "read-only receipt",
            || Ok(()),
        )?;
        Ok(record)
    })
}

impl Notice {
    pub(super) fn dispatch(
        &self,
        route: Result<&str, DeliveryError>,
        send: impl FnOnce(&str) -> Result<(), DeliveryError>,
    ) -> Result<(Delivery, Result<(), DeliveryError>), RepositoryError> {
        let event = if self.previous.is_some() {
            Event::Resend
        } else {
            Event::Start
        };
        let claim = advance(
            &self.root,
            &self.id,
            self.previous.as_ref(),
            event,
            match &route {
                Ok(target) => Some(*target),
                Err(_) => None,
            },
        )?;
        // Never hold the repository lock across hc. A crash leaves Sending,
        // which has no outgoing paste transition, even after a restart.
        let result = route.and_then(send);
        let finish = match &result {
            Ok(()) => Event::Success,
            Err(DeliveryError::Uncertain(_)) => Event::Ambiguous,
            Err(DeliveryError::Invalid(_) | DeliveryError::Refused(_)) => Event::Failure,
        };
        let receipt = advance(&self.root, &self.id, Some(&claim), finish, None)?;
        Ok((receipt, result))
    }
}

impl Steps {
    /// # Errors
    /// Reports invalid rows or unreadable receipts. No receipt means no known failure.
    pub fn delivery(&self, row: &OwnerStep) -> Result<Option<Delivery>, RepositoryError> {
        row.validate(&self.root, &self.prefix)?;
        load(&Records::Steps.local(&self.root)?, &row.id)
    }

    /// # Errors
    /// Requires a saved failure; dispatch rechecks it under the store lock.
    pub fn resend(&self, failed: &Delivery) -> Result<Notice, RepositoryError> {
        let row = self.failed_row(failed)?;
        Ok(self.notice(&row, Some(failed.clone())))
    }

    /// # Errors
    /// Refuses stale or non-failed receipts.
    pub fn clear_delivery(&self, failed: &Delivery) -> Result<(), RepositoryError> {
        self.failed_row(failed)?;
        advance(&self.root, &failed.id, Some(failed), Event::Clear, None).map(drop)
    }

    fn failed_row(&self, failed: &Delivery) -> Result<OwnerStep, RepositoryError> {
        if failed.state != State::Failed
            || Path::new(&failed.id).file_name() != Some(failed.id.as_ref())
        {
            return Err(invalid(&self.root, "expected a failed step result"));
        }
        let path = Records::Steps.source(&self.root, &failed.id)?;
        let row = decode(&path, &self.prefix)?;
        if !matches!(row.state, super::State::Done | super::State::CannotDo) {
            return Err(invalid(&path, "expected a resolved owner step"));
        }
        Ok(row)
    }

    pub(super) fn notice(&self, record: &OwnerStep, previous: Option<Delivery>) -> Notice {
        Notice {
            root: self.root.clone(),
            previous,
            ticket: record.ticket.clone(),
            id: record.id.clone(),
            state: record.state,
            result: record.result.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Action, Role};
    use super::*;
    use std::{fs, io::Write};

    fn outcome() -> (tempfile::TempDir, OwnerStep, Notice) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("tickets")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket.toml")).unwrap(),
            "prefix='app'"
        )
        .unwrap();
        assert!(
            std::process::Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        let store = Steps::open(root).unwrap();
        let row = store
            .create(None, "Check drive", "Run backup", None, "t1")
            .unwrap();
        let (done, notice) = store
            .respond(&row, Action::Done(None), Role::Owner)
            .unwrap();
        (temp, done, notice.unwrap())
    }

    #[test]
    fn restart_resend_and_clear() {
        let (temp, done, notice) = outcome();
        let offline = || Err(DeliveryError::Invalid("offline".into()));
        assert!(notice.dispatch(offline(), |_| Ok(())).unwrap().1.is_err());
        let store = Steps::open(temp.path()).unwrap();
        let failed = store.delivery(&done).unwrap().unwrap();
        assert_eq!(failed.state, State::Failed);
        let retry = store.resend(&failed).unwrap();
        assert!(retry.dispatch(offline(), |_| Ok(())).unwrap().1.is_err());
        assert!(store.clear_delivery(&failed).is_err());
        let latest = store.delivery(&done).unwrap().unwrap();
        let stale = store.resend(&latest).unwrap();
        store.clear_delivery(&latest).unwrap();
        assert!(stale.dispatch(Ok("t2"), |_| Ok(())).is_err());
        assert_eq!(
            store.delivery(&done).unwrap().unwrap().state,
            State::Cleared
        );
        assert_eq!(store.list().unwrap(), [done]);
    }

    #[test]
    fn racing_sender_cannot_block_the_winners_final_write() {
        let (temp, row, notice) = outcome();
        let (pasted, wait_for_paste) = std::sync::mpsc::channel();
        let winner = std::thread::scope(|scope| {
            let (ack, wait_for_ack) = std::sync::mpsc::channel();
            let first = &notice;
            let sender = scope.spawn(move || {
                first.dispatch(Ok("t42"), |target| {
                    pasted.send(target.to_owned()).unwrap();
                    wait_for_ack.recv().unwrap();
                    Ok(())
                })
            });
            assert_eq!(wait_for_paste.recv().unwrap(), "t42");
            // Hold the checkout lock through the acknowledgement, reproducing
            // the interval between a competing writer's mkdir and rmdir.
            Repository::with_write_lock(temp.path(), || {
                let mut duplicate = false;
                let second = notice.dispatch(Ok("t99"), |_| {
                    duplicate = true;
                    Ok(())
                });
                ack.send(()).unwrap();
                let result = sender.join().unwrap();
                assert!(second.is_err());
                assert!(!duplicate);
                result
            })
        });
        let reopened = Steps::open(temp.path()).unwrap();
        let saved = reopened.delivery(&row).unwrap().unwrap();
        assert_eq!(saved.state, State::Delivered, "{winner:?}");
        assert_eq!(saved.address.as_deref(), Some("t42"));
        assert_eq!(winner.unwrap().0, saved);
    }

    #[test]
    fn one_paste_across_senders() {
        let (temp, row, notice) = outcome();
        let sends = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for target in ["t42", "t99"] {
                let (notice, sends) = (&notice, &sends);
                scope.spawn(move || {
                    let _result = notice.dispatch(Ok(target), |_| {
                        sends.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        Ok(())
                    });
                });
            }
        });
        assert_eq!(sends.into_inner(), 1);
        let reopened = Steps::open(temp.path()).unwrap();
        let saved = reopened.delivery(&row).unwrap().unwrap();
        assert_eq!(saved.state, State::Delivered);
        assert!(matches!(saved.address.as_deref(), Some("t42" | "t99")));
        assert!(reopened.resend(&saved).is_err());
        assert!(notice.dispatch(Ok("t3"), |_| Ok(())).is_err());
    }

    #[test]
    fn interrupted_or_ambiguous_claim_cannot_rearm() {
        for interrupted in [true, false] {
            let (temp, row, notice) = outcome();
            if interrupted {
                advance(temp.path(), &row.id, None, Event::Start, Some("t2")).unwrap();
            } else {
                assert!(
                    notice
                        .dispatch(Ok("t2"), |_| Err(DeliveryError::Uncertain(
                            "timeout".into()
                        )))
                        .unwrap()
                        .1
                        .is_err()
                );
            }
            let store = Steps::open(temp.path()).unwrap();
            let saved = store.delivery(&row).unwrap().unwrap();
            assert_eq!(saved.address.as_deref(), Some("t2"));
            assert!(store.resend(&saved).is_err());
            assert!(store.clear_delivery(&saved).is_err());
            assert!(notice.dispatch(Ok("t3"), |_| Ok(())).is_err());
        }
        for row in TABLE {
            for &state in row.from {
                if step(state, row.event).is_ok_and(|s| s.effects.contains(&Effect::Paste)) {
                    assert!(matches!(state, State::New | State::Failed));
                }
            }
        }
    }
}
