use super::{
    Client, Listing, Snapshot, State, Terminal, Turn, scan_deadline, snapshot_client,
    snapshot_query, ticket_ids,
};
use crate::remote::terminal_id;
use std::{
    collections::BTreeMap,
    io,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildShortcut {
    Local(LocalBuild),
    Remote(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalBuild {
    address: String,
    created_ms: u64,
}

impl LocalBuild {
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Recheck the terminal rendered on the card, not some newer build for that ticket.
    /// # Errors
    /// Returns an error when Herdr cannot confirm whether the build is still running.
    pub fn still_building(&self, ticket: &str) -> io::Result<bool> {
        self.recheck(&snapshot_client()?, ticket, true)
    }

    /// Recheck the same live terminal even if its agent has stopped working.
    /// # Errors
    /// Returns an error when Herdr cannot confirm the terminal is live.
    pub fn still_live(&self, ticket: &str) -> io::Result<bool> {
        self.recheck(&snapshot_client()?, ticket, false)
    }

    fn recheck(&self, hc: &Client, ticket: &str, working_only: bool) -> io::Result<bool> {
        let deadline = scan_deadline(Duration::from_secs(2))?;
        match read_terminal(hc, &self.address, deadline) {
            Ok(current) if current.live() && current.created_ms.is_none() => {
                Err(io::ErrorKind::InvalidData.into())
            }
            Ok(current) => Ok(current.created_ms == Some(self.created_ms)
                && build_labels(&current, working_only).any(|id| id == ticket)),
            Err(error) => {
                // A failed get alone could be a timeout or a disconnected core.
                let listing: Listing = snapshot_query(hc, &["ls", "--json"], deadline)?;
                if listing.terminals.iter().any(|entry| {
                    entry.address == self.address && matches!(entry.state, State::Live)
                }) {
                    Err(error)
                } else {
                    Ok(false)
                }
            }
        }
    }
}

impl Snapshot {
    /// Card-only observation. Remote detail reads are best effort and must run
    /// outside slot observation, where only the local snapshot carries authority.
    #[must_use]
    pub fn build_shortcuts(&self) -> BTreeMap<String, BuildShortcut> {
        if !self.remote_shortcut_candidates.is_empty()
            && let Ok(client) = snapshot_client()
        {
            shortcuts(self, Some(&client))
        } else {
            shortcuts(self, None)
        }
    }

    /// Shortcuts for Home cards, including a stopped agent if its terminal is still live.
    #[must_use]
    pub fn live_build_shortcuts(&self) -> BTreeMap<String, LocalBuild> {
        self.ticket_terminals()
            .into_iter()
            .filter_map(|(id, build)| {
                let address = build.terminal;
                let created_ms = self
                    .terminals
                    .get(&address)?
                    .created_ms
                    .filter(|_| terminal_id(&address))?;
                Some((
                    id,
                    LocalBuild {
                        address,
                        created_ms,
                    },
                ))
            })
            .collect()
    }
}

fn read_terminal(hc: &Client, address: &str, deadline: Instant) -> io::Result<Terminal> {
    let terminal: Terminal = snapshot_query(hc, &["get", address, "--json"], deadline)?;
    if terminal.address.as_deref() != Some(address)
        || (terminal.live() && terminal.labels.is_none())
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(terminal)
}

fn build_labels(terminal: &Terminal, working_only: bool) -> impl Iterator<Item = &str> {
    terminal
        .build()
        .into_iter()
        .filter_map(move |(label, turn)| (!working_only || turn == Turn::Building).then_some(label))
        .flat_map(ticket_ids)
}

fn shortcuts(snapshot: &Snapshot, client: Option<&Client>) -> BTreeMap<String, BuildShortcut> {
    let mut result = BTreeMap::new();
    for (address, terminal) in &snapshot.terminals {
        let Some(created_ms) = terminal.created_ms.filter(|_| terminal_id(address)) else {
            continue;
        };
        for id in build_labels(terminal, true) {
            result.entry(id.to_owned()).or_insert_with(|| {
                BuildShortcut::Local(LocalBuild {
                    address: address.clone(),
                    created_ms,
                })
            });
        }
    }
    let (Some(hc), Ok(deadline)) = (client, scan_deadline(Duration::from_secs(2))) else {
        return result;
    };
    for address in &snapshot.remote_shortcut_candidates {
        if Instant::now() >= deadline {
            break;
        }
        let Some((machine, terminal)) = address.split_once('/') else {
            continue;
        };
        if machine.is_empty()
            || machine.starts_with('-')
            || machine.chars().any(char::is_whitespace)
            || !terminal_id(terminal)
        {
            continue;
        }
        let Ok(terminal) = read_terminal(hc, address, deadline) else {
            continue;
        };
        for id in build_labels(&terminal, true) {
            result
                .entry(id.to_owned())
                .or_insert_with(|| BuildShortcut::Remote(machine.to_owned()));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::herdr::live_snapshot;
    use std::{fs, io::Write, path::Path};

    fn client(root: &Path) -> Client {
        let script = root.join("hc");
        fs::File::create_new(&script).unwrap().write_all(br#"#!/bin/sh
case "$*" in
 'ls --json') echo '{"terminals":[{"address":"t7","state":"live"},{"address":"t8","state":"live"},{"address":"t9","state":"live"},{"address":"studio/t21","state":"live"}]}' ;;
 'get t7 --json') echo '{"address":"t7","created_ms":456,"state":"live","labels":{"ticket":"ex-1,ex-2"}}' ;;
 'get t8 --json') echo '{"address":"t8","state":"live","labels":{"ticket":"ex-3","scratch":"1"}}' ;;
 'get t9 --json') echo '{"address":"t9","state":"live","labels":{"ticket":"ex-4","role":"issue-chat"}}' ;;
 'get studio/t21 --json') echo '{"address":"studio/t21","state":"live","labels":{"ticket":"ex-5,ex-1"}}' ;;
 *) exit 3 ;;
esac
"#).unwrap();
        assert!(
            std::process::Command::new("chmod")
                .args(["700"])
                .arg(&script)
                .status()
                .unwrap()
                .success()
        );
        Client::Fixture {
            script,
            root: root.to_owned(),
        }
    }

    #[test]
    fn tracks_labelled_build_shortcuts_without_counting_remote_builds() {
        let root = tempfile::tempdir().unwrap();
        let hc = client(root.path());
        let snapshot = live_snapshot(&hc).unwrap();
        assert_eq!(snapshot.builds, ["ex-1,ex-2"]);
        assert!(!snapshot.ticket_terminals().contains_key("ex-5"));
        assert_eq!(
            snapshot.building_ids(),
            ["ex-1".into(), "ex-2".into()].into()
        );
        assert_eq!(
            shortcuts(&snapshot, Some(&hc)),
            BTreeMap::from([
                (
                    "ex-1".to_owned(),
                    BuildShortcut::Local(LocalBuild {
                        address: "t7".into(),
                        created_ms: 456
                    })
                ),
                (
                    "ex-2".to_owned(),
                    BuildShortcut::Local(LocalBuild {
                        address: "t7".into(),
                        created_ms: 456
                    })
                ),
                ("ex-5".to_owned(), BuildShortcut::Remote("studio".into())),
            ])
        );
    }
}
