use super::{FixOutcome, Pull, Receipt, Shell, decision};
use docket_core::owner_ops::pull_notice::ApprovalNotice;
use docket_core::pull::sent_back::{self, Attempt, Delivery, Record};
use gpui::{AppContext, Context};
use std::path::Path;

pub(super) enum Notice {
    Approval(ApprovalNotice),
    Fix {
        record: Box<Record>,
        attempt: Attempt,
        watched: bool,
    },
}
impl Notice {
    pub(super) fn watched(&self) -> bool {
        match self {
            Self::Approval(approval) => approval.watched(),
            Self::Fix { watched, .. } => *watched,
        }
    }
}

pub(super) fn restore(mut rows: Vec<Pull>) -> super::forge::Listing {
    for row in &mut rows {
        let blocked = decision::step(
            row.decision(false, decision::Scope::Allowed),
            decision::Event::SendBack,
        )
        .is_ok();
        match sent_back::read(&row.url, &row.head_ref_oid) {
            Ok(record) if blocked => row.sent_back = record,
            Ok(Some(record)) if matches!(record.delivery, Delivery::Sent(_)) => {
                row.sent_back = Some(record);
            }
            Err(_) if blocked => return Err("Cannot read saved send-back"),
            _ => {}
        }
    }
    Ok(rows)
}

// A listing started before a click can finish after delivery. Keep the
// newer receipt until a disk read has caught up.
pub(super) fn reconcile(
    mut rows: Vec<Pull>,
    fixes: &mut std::collections::BTreeMap<(String, String), Record>,
) -> Vec<Pull> {
    for row in &mut rows {
        if let Some(saved) = fixes.get(&row.key()) {
            if row.sent_back.as_ref().is_some_and(|r| {
                r == saved
                    || match (&saved.delivery, &r.delivery) {
                        (Delivery::Sent(_), Delivery::Sent(_)) => r.at >= saved.at,
                        (Delivery::Sent(_), _) => false,
                        (_, Delivery::Sent(_)) => true,
                        _ => r.at > saved.at,
                    }
            }) {
                fixes.remove(&row.key());
            } else {
                row.sent_back = Some(saved.clone());
            }
        }
    }
    rows
}

impl Pull {
    pub(super) fn key(&self) -> (String, String) {
        (self.url.clone(), self.head_ref_oid.clone())
    }
}

enum PublishError {
    Changed(Option<Box<Record>>),
    Failed(std::io::Error),
}

fn publish(
    root: &Path,
    record: Record,
    previous: Option<&Record>,
    watched: bool,
) -> Result<Notice, PublishError> {
    let attempt =
        Attempt::publish(root, &record, previous).map_err(|error| {
            match sent_back::read(&record.pull, &record.head) {
                Ok(latest) if latest.as_ref() != previous && latest.as_ref() != Some(&record) => {
                    PublishError::Changed(latest.map(Box::new))
                }
                _ => PublishError::Failed(error),
            }
        })?;
    if !watched {
        let _cleanup = docket_core::Repository::retire_pull_holds(
            root,
            &record.pull,
            std::time::SystemTime::now(),
        );
    }
    Ok(Notice::Fix {
        record: Box::new(record),
        attempt,
        watched,
    })
}

impl super::Feed {
    pub(crate) fn finish_fix(&mut self, record: Record, saved: bool) {
        let key = (record.pull.clone(), record.head.clone());
        self.sending.remove(&key);
        if saved {
            self.fix_errors.remove(&key);
        } else {
            self.fix_errors.insert(
                key.clone(),
                "Delivery receipt not saved. Check with the coordinator before retrying.".into(),
            );
        }
        self.update_fix(key, Some(record));
    }

    fn refresh_fix(&mut self, key: (String, String), record: Option<Record>) {
        // A listing may have observed delivery while the background attempt was returning.
        let delivered = self
            .listings
            .values()
            .flat_map(|cache| cache.rows.iter().flatten())
            .filter(|row| row.url == key.0 && row.head_ref_oid == key.1)
            .find_map(Pull::delivered_fix)
            .cloned();
        self.update_fix(key, delivered.or(record));
    }

    fn update_fix(&mut self, key: (String, String), record: Option<Record>) {
        for row in self
            .listings
            .values_mut()
            .flat_map(|cache| cache.rows.iter_mut().flatten())
        {
            if row.url == key.0 && row.head_ref_oid == key.1 {
                row.sent_back.clone_from(&record);
            }
        }
        if let Some(record) = record {
            self.fixes.insert(key, record);
        } else {
            self.fixes.remove(&key);
        }
    }
}

impl Shell {
    pub(super) fn complete_send_back(
        &mut self,
        root: &Path,
        fix: FixOutcome,
        cx: &mut Context<Self>,
    ) {
        if let Some(model) = &mut self.model
            && let Some(holds) = model.holds.get_mut(root)
        {
            holds.retain(|_, h| !h.waits_on.eq_ignore_ascii_case(&fix.record.pull));
        }
        let key = (fix.record.pull.clone(), fix.record.head.clone());
        self.pulls.finish_fix(fix.record, fix.saved);
        if fix.saved
            && let Some(addresses) = fix.conflict
        {
            self.pulls.fix_errors.insert(
                key,
                format!("Sent back · coordinator conflict: {}", addresses.join(", ")),
            );
        }
        if fix.deferred {
            self.resume_sent_back(root, cx);
        }
        cx.notify();
    }

    pub(super) fn send_back(
        &mut self,
        root: &Path,
        p: &Pull,
        event: decision::Event,
        cx: &mut Context<Self>,
    ) {
        self.send_back_current(root, p, Some(event), cx);
    }

    fn send_back_current(
        &mut self,
        root: &Path,
        p: &Pull,
        clicked_event: Option<decision::Event>,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.pull_action_checkout(root, &p.url) else {
            return;
        };
        let watched = repo.watched();
        let key = p.key();
        if !self.decisions_visible()
            || !self.desk.decision.pulls()
            || self.pulls.sending.contains_key(&key)
        {
            return;
        }
        let Some((cache, current)) = self.pulls.listings.get(root).and_then(|c| {
            c.rows
                .as_ref()?
                .iter()
                .find(|row| row.same_inputs(p))
                .map(|row| (c, row))
        }) else {
            return;
        };
        let previous = current.sent_back.as_ref();
        let state = cache.decision(current);
        let Some(event) = decision::action(state, previous) else {
            return;
        };
        if clicked_event.is_some_and(|expected| event != expected)
            || !decision::step(state, event)
                .is_ok_and(|next| next.effects.contains(&decision::Effect::RequestFix))
        {
            return;
        }
        let previous = previous.cloned();
        let record = current.request_fix();
        let root = root.to_owned();
        let pull = p.clone();
        self.pulls.sending.insert(key.clone(), Receipt::Saving);
        self.pulls.fix_errors.remove(&key);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let dir = root.clone();
            let saved = cx
                .background_spawn(async move { publish(&dir, record, previous.as_ref(), watched) })
                .await;
            drop(this.update(cx, |shell, cx| {
                match saved {
                    Ok(notice) => {
                        if let Some(log) = &shell.journal {
                            log.record(
                                "window",
                                Some(crate::model::name(&root)),
                                None,
                                docket_wire::Detail::SentBack {
                                    number: pull.number,
                                },
                            );
                        }
                        shell.tell_pull(&root, key.0, notice, cx);
                    }
                    Err(PublishError::Changed(latest)) => {
                        shell.pulls.sending.remove(&key);
                        shell.pulls.refresh_fix(key, latest.map(|record| *record));
                        if clicked_event.is_some() {
                            shell.send_back_current(&root, &pull, None, cx);
                        }
                    }
                    Err(PublishError::Failed(error)) => {
                        shell.pulls.sending.remove(&key);
                        shell
                            .pulls
                            .fix_errors
                            .insert(key, format!("Request not saved. {error}"));
                    }
                }
                cx.notify();
            }));
        })
        .detach();
    }
}
