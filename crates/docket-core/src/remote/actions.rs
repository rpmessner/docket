use super::{Question, now};
use crate::{
    coordinator, herdr,
    question::{Action, Questions, delivery},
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

fn digest(value: &impl Serialize) -> io::Result<String> {
    use sha2::{Digest as _, Sha256};
    use std::fmt::Write as _;
    let mut result = String::with_capacity(64);
    for byte in Sha256::digest(serde_json::to_vec(value)?) {
        write!(result, "{byte:02x}").map_err(io::Error::other)?;
    }
    Ok(result)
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
    /// # Errors
    /// Requires a serializable question.
    pub fn new(question: Question) -> io::Result<Self> {
        Ok(Self {
            version: version(&question)?,
            question,
        })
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
    pub project: String,
    pub target: String,
    pub version: String,
    pub op: String,
    pub args: Args,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Args {
    Accept { accept: bool },
    Write { write: String },
    Pick { pick: Vec<String> },
    Empty {},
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
}
#[derive(Serialize, Deserialize)]
struct Proof {
    project: String,
    target: String,
    version: String,
    at: String,
    message: Option<String>,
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

/// Hold the installation lock through reservation, publication and delivery.
#[derive(Debug)]
pub struct Book {
    pub store: String,
    dir: PathBuf,
    _lock: File,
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
            && let Ok(q) = Questions::open(Path::new(&p.project)).and_then(|s| s.show(&p.target))
            && version(&q)? == p.version
            && q.history.last().and_then(|e| e.remote_id.as_deref()) == Some(id)
        {
            row.outcome = Outcome::Confirmed {
                at: p.at.clone(),
                version: p.version.clone(),
                notice: if p.message.is_some() {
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
            },
        )?;
        Ok(self.receipt(&key.id, outcome))
    }
    /// # Errors
    /// Failure to establish durable publication is not a refusal. Look up the ID.
    pub fn act(&mut self, r: &Request) -> io::Result<Receipt> {
        if r.v != 1 || r.store != self.store {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let hash = digest(r)?;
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
        };
        let path = self.path(&r.id)?;
        save_private(&path, &row)?;
        row.outcome = self.execute(r, &mut row, &path)?;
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
        let Ok(action) = r.action() else {
            return Ok(refused("Unsupported question response"));
        };
        let root = Path::new(&r.project);
        let Ok(config) = coordinator::Config::read() else {
            return Ok(refused("Cannot read the project list"));
        };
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
            let route = config.resolve(root, &herdr::window_snapshot());
            let (_, sent) = delivery::answer_result(
                q.header.asked_by.as_ref(),
                Some(&route),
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
            at,
            version,
            notice,
        })
    }
}
