//! Check results and file lists are the costly part of a pull request listing.
//! The list asks only for the cheap fields; the two costly fields are fetched
//! per pull request, and only when its head changed since the last read or its
//! checks have not all finished (CI can finish without a head change).
use super::{Path, Repo, forge};
use docket_core::owner_ops::pull_listing::{ChangedPath, Check, OpenPull};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::PathBuf,
    process::Command,
    sync::{LazyLock, Mutex},
};

const CHEAP: &str = "number,title,url,headRefName,headRefOid,baseRefName,baseRefOid,createdAt,isDraft,isCrossRepository,mergeable,body,changedFiles";
const COSTLY: &str = "statusCheckRollup,files";

/// What was last read for one pull request, keyed by checkout and pull URL.
static SEEN: LazyLock<Mutex<HashMap<(PathBuf, String), Seen>>> = LazyLock::new(Mutex::default);

struct Seen {
    head: String,
    costly: Costly,
    /// Consecutive reads of this head that found no checks at all.
    empty_reads: u32,
}

/// No checks at all is either "no CI here" or "CI not registered yet". After this
/// many consecutive empty reads of one head it is treated as the former and the
/// pull request is no longer refetched, so a repo without workflows costs one
/// list per read. A head change or checks appearing starts over.
const EMPTY_SETTLES_AFTER: u32 = 2;

#[derive(Clone, Deserialize)]
struct Costly {
    #[serde(rename = "statusCheckRollup")]
    checks: Option<Vec<Check>>,
    files: Vec<ChangedPath>,
}

pub(in crate::pulls) fn list_command(repo: &Repo) -> Command {
    forge::command(&[
        "pr",
        "list",
        "--repo",
        &format!("github.com/{}", repo.slug()),
        "--state",
        "open",
        "--limit",
        &forge::MAX_ROWS.to_string(),
        "--json",
        CHEAP,
    ])
}

fn view_command(repo: &Repo, number: u64) -> Command {
    forge::command(&[
        "pr",
        "view",
        &number.to_string(),
        "--repo",
        &format!("github.com/{}", repo.slug()),
        "--json",
        COSTLY,
    ])
}

/// Fill in the check results and file list of each pull request that needs them.
/// A listing that already carries its checks (a full reply) is used as it is.
pub(super) fn complete(
    rows: &mut [OpenPull],
    repo: &Repo,
    root: &Path,
    mut fetch: impl FnMut(Command) -> Result<Vec<u8>, &'static str>,
) -> Result<(), &'static str> {
    const INVALID: &str = "Invalid gh response";
    let mut read = Vec::new();
    for row in rows.iter_mut().filter(|r| !r.metadata.has_checks()) {
        let key = (root.to_path_buf(), row.metadata.url.clone());
        let head = row.metadata.head_ref_oid.clone();
        let (cached, empty_before) = {
            let seen = SEEN.lock().map_err(|_e| INVALID)?;
            let same = seen.get(&key).filter(|seen| seen.head == head);
            (
                same.filter(|seen| seen.settled())
                    .map(|seen| (seen.costly.clone(), seen.empty_reads)),
                same.map_or(0, |seen| seen.empty_reads),
            )
        };
        let (costly, empty_reads) = if let Some(settled) = cached {
            settled
        } else {
            let bytes = fetch(view_command(repo, row.metadata.number))?;
            let costly = serde_json::from_slice::<Costly>(&bytes).map_err(|_e| INVALID)?;
            let empty = costly.checks.as_ref().is_none_or(Vec::is_empty);
            (
                costly,
                if empty {
                    empty_before.saturating_add(1)
                } else {
                    0
                },
            )
        };
        row.metadata.set_checks(costly.checks.clone());
        row.files.clone_from(&costly.files);
        read.push((
            key,
            Seen {
                head,
                costly,
                empty_reads,
            },
        ));
    }
    // Forget pull requests of this checkout that are no longer listed.
    let mut seen = SEEN.lock().map_err(|_e| INVALID)?;
    seen.retain(|(dir, _), _| dir != root);
    seen.extend(read);
    Ok(())
}

impl Seen {
    fn settled(&self) -> bool {
        self.costly.finished() || self.empty_reads >= EMPTY_SETTLES_AFTER
    }
}

impl Costly {
    fn finished(&self) -> bool {
        self.checks
            .as_ref()
            .is_some_and(|checks| !checks.is_empty() && checks.iter().all(Check::finished))
    }
}
