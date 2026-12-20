use super::{Question, now};
use crate::{
    coordinator, herdr,
    question::{Action, Questions, delivery},
    steps::{self, OwnerStep, Steps},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

/// # Errors
/// Requires OS randomness.
pub fn random_id() -> io::Result<String> {
    let mut raw = [0; 16];
    getrandom::fill(&mut raw).map_err(io::Error::other)?;
    let bytes = u128::from_le_bytes(raw);
    Ok(format!("{bytes:032x}"))
}

pub(crate) fn digest(value: &impl Serialize) -> io::Result<String> {
    use sha2::{Digest as _, Sha256};
    use std::fmt::Write as _;
    let mut result = String::with_capacity(64);
    for byte in Sha256::digest(serde_json::to_vec(value)?) {
        write!(result, "{byte:02x}").map_err(io::Error::other)?;
    }
    Ok(result)
}

/// # Errors
/// Requires a serializable step, including its hold timestamp and remote marker.
pub fn step_version(step: &OwnerStep) -> io::Result<String> {
    digest(step)
}

pub(crate) fn version(q: &Question) -> io::Result<String> {
    digest(q)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Card {
    pub version: String,
    #[serde(flatten)]
    pub question: Question,
}
impl Card {
    /// Project a question for paired machines, preserving the stored revision.
    /// # Errors
    /// Requires a serializable question.
    pub fn new(mut question: Question) -> io::Result<Self> {
        let version = version(&question)?;
        for entry in &mut question.history {
            entry.always = false;
        }
        Ok(Self { version, question })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub v: u32,
    pub store: String,
    pub id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub v: u32,
    pub store: String,
    pub id: String,
    #[serde(with = "super::coordinators::scope")]
    pub project: String,
    pub target: String,
    pub version: String,
    pub op: String,
    pub args: Args,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Args {
    ApprovePull(Box<crate::pull::signed::ApproveArgs>),
    Pull {
        url: String,
        head: String,
    },
    OutcomeUrl {
        url: String,
    },
    Address {
        address: String,
    },
    Accept {
        accept: bool,
    },
    Write {
        write: String,
    },
    Pick {
        pick: Vec<String>,
    },
    Result {
        result: String,
    },
    Reason {
        reason: String,
    },
    Empty {},
    Ready {
        ids: Vec<String>,
    },
    Batch {
        scope: String,
        ids: Vec<String>,
    },
    Undo {
        receipt: String,
    },
    Limit {
        #[serde(deserialize_with = "Deserialize::deserialize")]
        limit: Option<u32>,
    },
}

#[derive(Debug, Serialize)]
pub struct Lookup<'a> {
    pub v: u32,
    pub read: &'a str,
    pub lookup: &'a [String],
}
impl Request {
    #[must_use]
    pub fn key(&self) -> Key {
        Key {
            v: self.v,
            store: self.store.clone(),
            id: self.id.clone(),
        }
    }
    fn action(&self) -> Result<Option<Action>, ()> {
        match (self.op.as_str(), &self.args) {
            ("answer", Args::Accept { accept: true }) => Ok(Some(Action::Accept)),
            ("answer", Args::Pick { pick }) => Ok(Some(Action::Pick(pick.clone()))),
            ("answer", Args::Write { write }) => Ok(Some(Action::Write(write.clone()))),
            ("set_aside", Args::Empty {}) => Ok(Some(Action::SetAside)),
            ("need_evidence", Args::Empty {}) => Ok(Some(Action::RequestEvidence)),
            ("reopen", Args::Empty {}) => Ok(Some(Action::Reopen)),
            ("resend_notice", Args::Empty {}) => Ok(None),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Notice {
    None,
    Delivered,
    Failed,
    Unknown,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Outcome {
    Confirmed {
        #[serde(skip_serializing_if = "Option::is_none")]
        address: Option<String>,
        at: String,
        version: String,
        notice: Notice,
    },
    Changed {
        reason: String,
    },
    Refused {
        reason: String,
    },
    Pending,
    Absent,
    Duplicate {
        original: Box<Receipt>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Receipt {
    pub v: u32,
    pub id: String,
    pub store: String,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Serialize, Deserialize)]
struct Record {
    digest: Option<String>,
    outcome: Outcome,
    proof: Option<Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    undo: Option<crate::repository::WorkUndo>,
}
#[derive(Serialize, Deserialize)]
struct Proof {
    #[serde(default)]
    step: bool,
    project: String,
    target: String,
    version: String,
    at: String,
    message: Option<String>,
}

impl Proof {
    fn published(&self, id: &str) -> io::Result<bool> {
        let root = Path::new(&self.project);
        if self.step {
            let Ok(Some(row)) = Steps::open(root).and_then(|s| s.remote_outcome(&self.target))
            else {
                return Ok(false);
            };
            return Ok(row.remote_id.as_deref() == Some(id) && step_version(&row)? == self.version);
        }
        let Ok(q) = Questions::open(root).and_then(|s| s.show(&self.target)) else {
            return Ok(false);
        };
        Ok(version(&q)? == self.version
            && q.history.last().and_then(|e| e.remote_id.as_deref()) == Some(id))
    }
}

/// Replace one private file without exposing partial JSON.
/// # Errors
/// Propagates serialization, publication and durability errors.
pub fn save_private(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut file, value)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    File::open(dir)?.sync_all()
}

/// Inputs required to verify and publish a signed `approve_pull` action.
#[derive(Debug)]
pub struct SignedApproveContext<'a> {
    pub gate: &'a crate::pull::signed::DeploymentGate,
    pub trust: &'a crate::pull::signed::TrustStore,
    pub journal: &'a crate::pull::signed::ApprovalJournal,
    pub provider: &'a dyn crate::pull::signed::KeyProvider,
    pub tracked_checkout: Option<&'a Path>,
    pub now: jiff::Timestamp,
    pub now_mono: std::time::Instant,
}

struct PublishAttempt<'a> {
    id: &'a str,
    signed_req: &'a crate::pull::signed::SignedApproveRequest,
    pair: &'a crate::pull::signed::PairingRecord,
    trust_lock: &'a crate::pull::signed::TrustLock<'a>,
    deadline: std::time::Instant,
}

/// Hold the installation lock through reservation, publication and delivery.
#[derive(Debug)]
pub struct Book {
    pub store: String,
    dir: PathBuf,
    _lock: File,
}
fn execute_step(r: &Request, row: &mut Record, path: &Path) -> io::Result<Outcome> {
    let action = match (r.op.as_str(), &r.args) {
        ("step_done", Args::Empty {}) => steps::Action::Done(None),
        ("step_done", Args::Result { result }) => steps::Action::Done(Some(result)),
        ("step_cannot_do", Args::Reason { reason }) => steps::Action::CannotDo(reason),
        _ => return Ok(refused("Check the step result or reason.")),
    };
    let Ok(store) = Steps::open(Path::new(&r.project)) else {
        return Ok(refused("Cannot open this project"));
    };
    let Ok(rows) = store.list() else {
        return Ok(refused("Cannot read the steps"));
    };
    let changed = Outcome::Changed {
        reason: "The step changed. Review it again.".into(),
    };
    let Some(seen) = rows.iter().find(|s| s.id == r.target) else {
        return Ok(changed);
    };
    if seen.state != steps::State::Open || step_version(seen)? != r.version {
        return Ok(changed);
    }
    let result = store.remote_respond(seen, action, &r.id, |record| {
        row.proof = Some(Proof {
            step: true,
            project: r.project.clone(),
            target: r.target.clone(),
            version: step_version(record)?,
            at: record.resolved.clone().ok_or(io::ErrorKind::InvalidData)?,
            message: None,
        });
        save_private(path, row)
    });
    let (_, notice) = match result {
        Ok(saved) => saved,
        Err(_) if row.proof.is_some() => return Ok(Outcome::Pending),
        Err(_) => {
            if store.list().is_ok_and(|current| !current.contains(seen)) {
                return Ok(changed);
            }
            return Ok(refused("Check the step and your response, then try again."));
        }
    };
    let proof = row.proof.as_ref().ok_or(io::ErrorKind::InvalidData)?;
    let notice = match notice.map(|n| n.attempt()) {
        None => Notice::None,
        Some(Ok(())) => Notice::Delivered,
        Some(Err(delivery::DeliveryError::Uncertain(_))) => Notice::Unknown,
        Some(Err(_)) => Notice::Failed,
    };
    Ok(Outcome::Confirmed {
        at: proof.at.clone(),
        address: None,
        version: proof.version.clone(),
        notice,
    })
}
fn valid(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
fn refused(reason: &str) -> Outcome {
    Outcome::Refused {
        reason: reason.into(),
    }
}
impl Book {
    /// # Errors
    /// Requires a writable private installation directory and intact identity.
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("lock"))?;
        lock.lock()?;
        let path = dir.join("identity");
        if !path.try_exists()? {
            save_private(&path, &random_id()?)?;
        }
        let store: String = serde_json::from_reader(File::open(path)?)?;
        if !valid(&store) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Self {
            store,
            dir: dir.into(),
            _lock: lock,
        })
    }
    fn receipt(&self, id: &str, outcome: Outcome) -> Receipt {
        Receipt {
            v: 1,
            id: id.into(),
            store: self.store.clone(),
            outcome,
        }
    }
    fn path(&self, id: &str) -> io::Result<PathBuf> {
        if !valid(id) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(self.dir.join(format!("{}-{id}.json", self.store)))
    }
    fn record(&self, id: &str) -> io::Result<Option<Record>> {
        let path = self.path(id)?;
        if !path.try_exists()? {
            return Ok(None);
        }
        let mut row: Record = serde_json::from_reader(File::open(&path)?)?;
        // Only the exact post-image, including this intent's history marker,
        // proves a publication interrupted before the receipt was completed.
        if row.outcome == Outcome::Pending
            && let Some(p) = &row.proof
            && p.published(id)?
        {
            row.outcome = Outcome::Confirmed {
                at: p.at.clone(),
                address: None,
                version: p.version.clone(),
                notice: if p.step || p.message.is_some() {
                    Notice::Unknown
                } else {
                    Notice::None
                },
            };
            save_private(&path, &row)?;
        }
        Ok(Some(row))
    }
    /// # Errors
    /// An unreadable record is never absence.
    pub fn lookup(&self, id: &str) -> io::Result<Receipt> {
        Ok(self.receipt(id, self.record(id)?.map_or(Outcome::Absent, |r| r.outcome)))
    }
    /// # Errors
    /// Requires the pinned installation and a durable tombstone.
    pub fn retire(&self, key: &Key) -> io::Result<Receipt> {
        if key.v != 1 || key.store != self.store {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let receipt = self.lookup(&key.id)?;
        if receipt.outcome != Outcome::Absent {
            return Ok(receipt);
        }
        let outcome = Outcome::Changed {
            reason: "retired".into(),
        };
        save_private(
            &self.path(&key.id)?,
            &Record {
                digest: None,
                outcome: outcome.clone(),
                proof: None,
                undo: None,
            },
        )?;
        Ok(self.receipt(&key.id, outcome))
    }
    /// # Errors
    /// Failure to establish durable publication is not a refusal. Look up the ID.
    pub fn act(&mut self, r: &Request) -> io::Result<Receipt> {
        if r.op == "approve_pull" {
            // Production default fails closed until Rule 1 host isolation and
            // non-exportable hardware key providers are verified.
            let gate = crate::pull::signed::DeploymentGate::default();
            if !gate.is_enabled() {
                return Ok(self.receipt(
                    &r.id,
                    refused(
                        "Signed far approval is disabled until host isolation and hardware key providers are verified.",
                    ),
                ));
            }
        }
        self.reserve(r, None)
    }

    /// Execute a signed `approve_pull` request on the recording machine with explicit
    /// Rule 1 deployment gate, protected trust store, approval journal, key provider,
    /// and live GitHub/review eligibility verifier.
    ///
    /// Authenticates before reserving; replays are refused (never `Duplicate`);
    /// writes zero approvals on refusal and at most one strict v2 receipt on success.
    ///
    /// # Errors
    /// Propagates lock or durable storage errors.
    pub fn act_signed_approve(
        &self,
        r: &Request,
        context: &SignedApproveContext<'_>,
        live_check: impl FnOnce(&Path, &str, &str, &str) -> Result<(), String>,
    ) -> io::Result<Receipt> {
        use crate::pull::signed::SignedApproveRequest;
        if !context.gate.is_enabled() {
            return Ok(self.receipt(
                &r.id,
                refused(
                    "Signed far approval is disabled until host isolation and hardware key providers are verified.",
                ),
            ));
        }
        if r.v != 1 || r.store != self.store || r.op != "approve_pull" {
            return Ok(self.receipt(&r.id, refused("Invalid signed approval request.")));
        }
        let Args::ApprovePull(args) = &r.args else {
            return Ok(self.receipt(&r.id, refused("Unsigned approval request refused.")));
        };
        let signed_req = SignedApproveRequest {
            v: r.v,
            store: r.store.clone(),
            project: r.project.clone(),
            target: r.target.clone(),
            version: r.version.clone(),
            id: r.id.clone(),
            op: r.op.clone(),
            head: args.head.clone(),
            challenge: args.challenge.clone(),
            signature: args.signature.clone(),
        };
        context.trust.with_lock(|trust_lock| {
            let c = &signed_req.challenge.challenge;
            let Some(pair) = trust_lock.find_active_recording(&c.transcript_id, c.epoch)? else {
                return Ok(self.receipt(
                    &r.id,
                    refused("Pairing ended. Pair both windows again or approve locally."),
                ));
            };
            let Ok((issued, expires)) = signed_req.verify(&pair) else {
                return Ok(
                    self.receipt(&r.id, refused("Signed approval proof failed verification."))
                );
            };
            if context.now < issued || context.now > expires {
                return Ok(self.receipt(
                    &r.id,
                    refused("Request expired. Refresh and approve again."),
                ));
            }
            let deadline = match context
                .journal
                .reserve_with_deadline(&signed_req, context.now_mono)
            {
                Ok((_, deadline)) => deadline,
                Err(err) => {
                    let kind = err.kind();
                    let reason = if kind == io::ErrorKind::TimedOut {
                        "Request expired. Refresh and approve again."
                    } else if kind == io::ErrorKind::AlreadyExists {
                        "Approval request replay refused."
                    } else if kind == io::ErrorKind::PermissionDenied {
                        "Pairing ended. Pair both windows again or approve locally."
                    } else {
                        "No active challenge for this approval attempt."
                    };
                    return Ok(self.receipt(&r.id, refused(reason)));
                }
            };
            let attempt = PublishAttempt {
                id: &r.id,
                signed_req: &signed_req,
                pair: &pair,
                trust_lock,
                deadline,
            };
            self.publish_signed_approve(&attempt, context, live_check)
        })
    }

    fn publish_signed_approve(
        &self,
        attempt: &PublishAttempt<'_>,
        context: &SignedApproveContext<'_>,
        live_check: impl FnOnce(&Path, &str, &str, &str) -> Result<(), String>,
    ) -> io::Result<Receipt> {
        use crate::pull::receipt::{PairedPublish, Store};
        let id = attempt.id;
        let signed_req = attempt.signed_req;
        let pair = attempt.pair;
        let Some(checkout) = context.tracked_checkout else {
            context
                .journal
                .mark_refused(id, "Project is not a tracked checkout")?;
            return Ok(self.receipt(
                id,
                refused("Signed far approval is only permitted for tracked projects."),
            ));
        };
        let Ok(store) = Store::local(&signed_req.target, checkout, false) else {
            context
                .journal
                .mark_refused(id, "Cannot resolve pull receipt store")?;
            return Ok(self.receipt(
                id,
                refused("Cannot resolve tracked checkout for this pull request."),
            ));
        };
        let store = store.with_trust_root(context.trust.root().to_path_buf());
        let publish = store.publish_paired_with_trust_lock(
            PairedPublish {
                head: &signed_req.head,
                at: context.now,
                window: pair.approving_name.clone(),
                proof: signed_req.clone(),
                key_handle: &pair.key_handle,
            },
            attempt.trust_lock,
            context.provider,
            || {
                live_check(
                    checkout,
                    &signed_req.target,
                    &signed_req.head,
                    &signed_req.version,
                )
                .map_err(io::Error::other)?;
                if std::time::Instant::now().max(context.now_mono) > attempt.deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Request expired. Refresh and approve again.",
                    ));
                }
                if attempt
                    .trust_lock
                    .find_active_recording(&pair.transcript_id, pair.epoch)?
                    .is_none()
                {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "Pairing ended. Pair both windows again or approve locally.",
                    ));
                }
                Ok(())
            },
        );
        match publish {
            Ok(()) => {
                context.journal.mark_committed(id, context.now)?;
                Ok(self.receipt(
                    id,
                    Outcome::Confirmed {
                        address: None,
                        at: context.now.to_string(),
                        version: signed_req.version.clone(),
                        notice: Notice::None,
                    },
                ))
            }
            Err(err) => {
                let msg = err.to_string();
                context.journal.mark_refused(id, &msg)?;
                Ok(self.receipt(id, refused(&msg)))
            }
        }
    }

    /// Non-owner requests share the durable reservation, never the owner executor.
    /// # Errors
    /// Rejects invalid envelopes and failures writing the receipt book.
    pub fn notify(&mut self, r: &Request) -> io::Result<Receipt> {
        self.reserve(r, Some(super::notify::execute))
    }

    fn reserve(&self, r: &Request, notify: Option<fn(&Request) -> Outcome>) -> io::Result<Receipt> {
        if r.v != 1 || r.store != self.store {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let hash = if notify.is_some() {
            digest(&("notify", r))?
        } else {
            digest(r)?
        };
        if let Some(old) = self.record(&r.id)? {
            let outcome = if old.digest.is_some_and(|d| d != hash) {
                refused("This ID belongs to another request")
            } else {
                Outcome::Duplicate {
                    original: Box::new(self.receipt(&r.id, old.outcome)),
                }
            };
            return Ok(self.receipt(&r.id, outcome));
        }
        let mut row = Record {
            digest: Some(hash),
            outcome: Outcome::Pending,
            proof: None,
            undo: None,
        };
        let path = self.path(&r.id)?;
        save_private(&path, &row)?;
        row.outcome = if let Some(send) = notify {
            send(r)
        } else {
            self.execute(r, &mut row, &path)?
        };
        save_private(&path, &row)?;
        Ok(self.receipt(&r.id, row.outcome))
    }
    fn saved_notice(&self, r: &Request, q: &Question) -> io::Result<Option<String>> {
        let Some(original) = q.history.last().and_then(|e| e.remote_id.as_deref()) else {
            return Ok(None);
        };
        let Some(saved) = self.record(original)? else {
            return Ok(None);
        };
        if !matches!(
            saved.outcome,
            Outcome::Confirmed {
                notice: Notice::Failed | Notice::Unknown,
                ..
            }
        ) {
            return Ok(None);
        }
        Ok(saved
            .proof
            .filter(|p| p.version == r.version && p.project == r.project && p.target == r.target)
            .and_then(|p| p.message))
    }
    fn execute(&self, r: &Request, row: &mut Record, path: &Path) -> io::Result<Outcome> {
        let root = Path::new(&r.project);
        let Ok(config) = coordinator::Config::read() else {
            return Ok(refused("Cannot read the project list"));
        };
        if matches!(r.op.as_str(), "send_back" | "retry_send_back") {
            return Ok(super::pulls::execute(&config, r));
        }
        if r.target == "coordinator" || r.op == "issue_chat" {
            return Ok(super::coordinators::execute(&config, r));
        }
        if r.project.is_empty() && r.op == "set_limit" {
            return Ok(crate::repository::global_limit(r));
        }
        if !root.is_absolute()
            || !config
                .repos
                .iter()
                .cloned()
                .map(docket_platform::expand_home)
                .any(|p| p.to_str() == Some(&r.project))
        {
            return Ok(refused("Project not configured"));
        }
        if matches!(r.op.as_str(), "step_done" | "step_cannot_do") {
            return execute_step(r, row, path);
        }
        if matches!(
            r.op.as_str(),
            "mark_go"
                | "batch_go"
                | "clear_go"
                | "park_ticket"
                | "bring_back"
                | "still_wanted"
                | "close_stale"
                | "undo"
                | "set_limit"
        ) {
            let undo = if let ("undo", Args::Undo { receipt }) = (r.op.as_str(), &r.args) {
                if !valid(receipt) {
                    return Ok(refused("Invalid receipt"));
                }
                let Some(old) = self.record(receipt)? else {
                    return Ok(refused("Unknown receipt"));
                };
                let (Outcome::Confirmed { version, .. }, Some(undo)) = (old.outcome, old.undo)
                else {
                    return Ok(refused("Cannot undo this action"));
                };
                if version != r.version {
                    return Ok(Outcome::Changed {
                        reason: "Work changed since this action.".into(),
                    });
                }
                Some(undo)
            } else {
                None
            };
            let (outcome, saved) = crate::Repository::remote_work(r, undo.as_ref());
            row.undo = saved;
            return Ok(outcome);
        }
        self.execute_question(r, row, path, &config)
    }

    fn execute_question(
        &self,
        r: &Request,
        row: &mut Record,
        path: &Path,
        config: &coordinator::Config,
    ) -> io::Result<Outcome> {
        let root = Path::new(&r.project);
        let Ok(action) = r.action() else {
            return Ok(refused("Unsupported question response"));
        };
        let Ok(questions) = Questions::open(root) else {
            return Ok(refused("Cannot open this project"));
        };
        let result = questions.remote_change(r, action, |change| {
            let q = &change.question;
            let at = q
                .history
                .last()
                .ok_or(io::ErrorKind::InvalidData)?
                .at
                .clone();
            row.proof = Some(Proof {
                step: false,
                project: r.project.clone(),
                target: r.target.clone(),
                version: version(q)?,
                at,
                message: change.notification.clone(),
            });
            save_private(path, row)
        });
        let change = match result {
            Ok(Some(change)) => change,
            Ok(None) => {
                return Ok(Outcome::Changed {
                    reason: "The question changed. Review it again.".into(),
                });
            }
            Err(_) if row.proof.is_some() => return Ok(Outcome::Pending),
            Err(_) => {
                return Ok(refused(
                    "Check the question and your answer, then try again.",
                ));
            }
        };
        let q = change.question;
        let (at, message) = if let Some(proof) = &row.proof {
            (proof.at.clone(), change.notification)
        } else {
            let Some(message) = self.saved_notice(r, &q)? else {
                return Ok(refused("No matching undelivered notice"));
            };
            (now(), Some(message))
        };
        let version = version(&q)?;
        let notice = if let Some(message) = message {
            let routes = config.notices(root, &herdr::window_snapshot());
            let route = routes.ticket(q.header.ticket.as_deref());
            let (_, sent) = delivery::answer_result(
                q.header.asked_by.as_ref(),
                Some(route),
                &r.target,
                q.header.status,
                &message,
            );
            match sent {
                Ok(()) => Notice::Delivered,
                Err(delivery::DeliveryError::Uncertain(_)) => Notice::Unknown,
                Err(delivery::DeliveryError::Refused(_) | delivery::DeliveryError::Invalid(_)) => {
                    Notice::Failed
                }
            }
        } else {
            Notice::None
        };
        Ok(Outcome::Confirmed {
            address: None,
            at,
            version,
            notice,
        })
    }
}
