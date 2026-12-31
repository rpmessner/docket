//! Versioned wire contract for commands and their replies.

use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fmt,
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

/// The same table is read by the installer and staged by the updater.
pub const JSON: &str = include_str!("consumer_contract.json");

/// Stable wire codes, independent of the wording of a CLI diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalCode {
    NoMatchingAsk,
    NoAction,
    NotFound,
    NotAllowed,
    OwnerOnly,
    AskConflict,
    InvalidArguments,
    UnknownCommand,
    DocketFailed,
}

impl RefusalCode {
    /// Retain a refusal's meaning across existing I/O error interfaces.
    pub fn error(self, kind: io::ErrorKind, message: impl Into<String>) -> io::Error {
        io::Error::new(kind, Diagnostic(self, message.into()))
    }

    #[must_use]
    pub fn from_error(error: &io::Error) -> Self {
        error
            .get_ref()
            .and_then(|source| source.downcast_ref::<Diagnostic>())
            .map_or(Self::DocketFailed, |diagnostic| diagnostic.0)
    }
}

#[derive(Debug)]
struct Diagnostic(RefusalCode, String);

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.1)
    }
}

impl std::error::Error for Diagnostic {}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub version: u64,
    pub consumers: Vec<Consumer>,
    pub pickup_values: Vec<String>,
    pub retired_pickup_values: BTreeMap<String, u64>,
    pub guard_paths_keys: Vec<String>,
    /// JSON fields read by script consumers. The name predates the expanded inventory.
    pub launcher_fields: BTreeMap<String, Vec<String>>,
    /// Command paths and the flags callers pass, not all flags the parser accepts.
    #[serde(default)]
    pub commands: BTreeMap<String, Vec<String>>,
    /// Positional arguments, for commands whose callers pass any.
    #[serde(default)]
    pub command_arguments: BTreeMap<String, Vec<String>>,
    /// Result values that have no object fields, including one legacy text read.
    #[serde(default)]
    pub scalar_results: BTreeMap<String, String>,
    #[serde(default)]
    pub refusal_fields: Vec<String>,
    #[serde(default)]
    pub refusal_codes: Vec<RefusalCode>,
    /// Stable values read from existing result records, not CLI errors.
    #[serde(default)]
    pub result_codes: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Consumer {
    pub id: String,
    pub name: String,
    pub declaration: String,
    pub wait: String,
    pub must_learn: String,
}

/// An existing issue-chat capability declaration can name the executable that
/// accepts `--issue TICKET --headless --json`. It does not gate installs.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LauncherDeclaration {
    version: u64,
    #[serde(default)]
    issue_chat: bool,
    executable: Option<PathBuf>,
}

impl LauncherDeclaration {
    #[must_use]
    pub fn read(path: &Path) -> Option<Self> {
        const LIMIT: u16 = 8192;
        if !path.is_file() {
            return None;
        }
        let Ok(file) = File::open(path) else {
            return None;
        };
        let mut bytes = Vec::new();
        if file
            .take(u64::from(LIMIT).saturating_add(1))
            .read_to_end(&mut bytes)
            .is_err()
            || bytes.len() > usize::from(LIMIT)
            || !bytes.trim_ascii_start().starts_with(b"{")
        {
            return None;
        }
        let Ok(declaration) = serde_json::from_slice::<Self>(&bytes) else {
            return None;
        };
        (declaration.version > 0).then_some(declaration)
    }

    #[must_use]
    pub const fn version(&self) -> u64 {
        self.version
    }

    pub(crate) fn issue_chat_executable(self) -> Option<PathBuf> {
        let path = self.executable?;
        if !self.issue_chat || !path.is_absolute() || !path.is_file() {
            return None;
        }
        let Ok(executable) = path.canonicalize() else {
            return None;
        };
        Some(executable)
    }
}

#[cfg(test)]
mod tests {
    use super::{Contract, JSON, RefusalCode};
    use std::path::Path;

    fn release(version: u64) -> Contract {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/consumer-contract/{version}.json"));
        serde_json::from_slice(&std::fs::read(path).expect("add a snapshot for the new version"))
            .unwrap()
    }

    fn matches_release(contract: &Contract, mut snapshot: Contract) -> bool {
        if contract.version == 1
            && snapshot.launcher_fields.iter().all(|(path, fields)| {
                contract
                    .launcher_fields
                    .get(path)
                    .is_some_and(|current| fields.iter().all(|field| current.contains(field)))
            })
        {
            snapshot
                .launcher_fields
                .clone_from(&contract.launcher_fields);
        }
        if contract.version == 1
            && snapshot.commands.iter().all(|(verb, flags)| {
                contract
                    .commands
                    .get(verb)
                    .is_some_and(|current| flags.iter().all(|flag| current.contains(flag)))
            })
        {
            snapshot.commands.clone_from(&contract.commands);
        }
        contract == &snapshot
    }

    #[test]
    fn current_contract_lists_the_instruction_verbs() {
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        for verb in [
            "new", "outcome", "stop", "resume", "status", "pending", "check",
        ] {
            assert!(
                contract
                    .commands
                    .contains_key(&format!("instruction {verb}")),
                "{verb}"
            );
        }
        let mut released = release(1);
        released
            .commands
            .insert("instruction new".into(), vec!["--text".into()]);
        released.commands.insert("instruction gone".into(), vec![]);
        assert!(!matches_release(&contract, released));
    }

    #[test]
    fn guard_hook_remains_the_only_consumer_and_guard_keys_do_not_change() {
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        let released = release(3);
        let guard = released
            .consumers
            .into_iter()
            .find(|c| c.id == "guard-hook");
        assert_eq!(contract.consumers.len(), 1);
        assert_eq!(contract.consumers.first(), guard.as_ref());
        assert_eq!(contract.guard_paths_keys, released.guard_paths_keys);
    }

    #[test]
    fn v1_does_not_allow_removing_a_released_launcher_field() {
        let mut contract = release(1);
        contract
            .launcher_fields
            .get_mut("capacity")
            .unwrap()
            .retain(|key| key != "running");
        assert!(!matches_release(&contract, release(1)));
    }

    #[test]
    fn v2_does_not_allow_removing_a_command_field_or_refusal_code() {
        let snapshot = release(2);
        let mut missing_command = snapshot.clone();
        assert!(missing_command.commands.remove("slot withdraw").is_some());
        assert!(!matches_release(&missing_command, snapshot.clone()));
        let mut missing_field = snapshot.clone();
        missing_field
            .launcher_fields
            .get_mut("pull show")
            .unwrap()
            .retain(|key| key != "reason");
        assert!(!matches_release(&missing_field, snapshot.clone()));
        let mut missing_code = snapshot.clone();
        missing_code
            .refusal_codes
            .retain(|code| *code != RefusalCode::NoMatchingAsk);
        assert!(!matches_release(&missing_code, snapshot));
    }

    #[test]
    fn changed_contract_requires_a_new_release_snapshot() {
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        let version = contract.version;
        assert!(
            matches_release(&contract, release(version)),
            "only additive launcher fields are allowed in v1; for other changes, bump the version and add a new snapshot"
        );
        for (name, &retired) in &contract.retired_pickup_values {
            assert!(contract.pickup_values.contains(name));
            assert!(retired > 0 && retired <= version);
        }
        // A live endpoint must retire individual spellings before removing them.
        // v5 removes the endpoint itself: Ready is now a saved column.
        if let Some(prior) = version.checked_sub(1).filter(|&v| v > 0)
            && contract.launcher_fields.contains_key("ready --go")
        {
            let previous = release(prior);
            for old in previous.pickup_values {
                assert!(
                    contract.pickup_values.contains(&old)
                        || previous
                            .retired_pickup_values
                            .get(&old)
                            .is_some_and(|&v| v > 0 && v <= prior),
                    "pickup {old} must still work during the version that retires it"
                );
            }
        }
    }
}
