//! Dispatch and guard wire contract. Before removing a pickup spelling,
//! publish it as retired for one contract version while it still works.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The same table is read by the installer and staged by the updater.
pub const JSON: &str = include_str!("consumer_contract.json");

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub version: u64,
    pub consumers: Vec<Consumer>,
    pub pickup_values: Vec<String>,
    pub retired_pickup_values: BTreeMap<String, u64>,
    pub guard_paths_keys: Vec<String>,
    pub launcher_fields: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Consumer {
    pub id: String,
    pub name: String,
    pub declaration: String,
    pub wait: String,
    pub must_learn: String,
}

#[cfg(test)]
mod tests {
    use super::{Contract, JSON};
    use std::path::Path;

    fn release(version: u64) -> Contract {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("tests/fixtures/consumer-contract/{version}.json"));
        serde_json::from_slice(&std::fs::read(path).expect("add a snapshot for the new version"))
            .unwrap()
    }

    #[test]
    fn changed_contract_requires_a_new_release_snapshot() {
        let contract: Contract = serde_json::from_str(JSON).unwrap();
        let version = contract.version;
        assert_eq!(
            contract,
            release(version),
            "bump the version; don't edit its released snapshot"
        );
        for (name, &retired) in &contract.retired_pickup_values {
            assert!(contract.pickup_values.contains(name));
            assert!(retired > 0 && retired <= version);
        }
        if let Some(prior) = version.checked_sub(1).filter(|&v| v > 0) {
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
