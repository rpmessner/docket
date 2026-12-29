use super::{Pull, compare_freshness};
use docket_core::{
    forge,
    pull::{
        receipt::{
            Allowed, BaseFreshness, CheckRollup, CheckStatus, LiveCheck, MergeEvaluation,
            ProjectType, PullChanges, PullHead, Refused, Store, TypedPolicy, Verdict,
            evaluate_checks,
        },
        records::FileList,
    },
};
use serde::Deserialize;
use std::{
    ffi::OsStr,
    process::Command,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(in crate::pulls) struct MergeInfo {
    url: String,
    head: String,
    pub(in crate::pulls) project_type: ProjectType,
    pub(in crate::pulls) outstanding_policy: Option<TypedPolicy>,
    pub(in crate::pulls) ticket_rule: Option<TicketRule>,
    pub(in crate::pulls) status: TicketDecision,
}

#[derive(Clone)]
pub(in crate::pulls) enum TicketDecision {
    Waiting,
    Blocked(String),
    Approved(jiff::Timestamp),
    Exempt,
    Other,
}

#[derive(Clone)]
pub(in crate::pulls) struct TicketRule {
    pub(in crate::pulls) exception: docket_core::rules::exception::Exception,
    pub(in crate::pulls) snapshot: Vec<docket_core::rules::exception::Exception>,
}

impl From<MergeEvaluation<'_>> for MergeInfo {
    fn from(value: MergeEvaluation<'_>) -> Self {
        Self {
            url: value.pull.to_owned(),
            head: value.head.to_owned(),
            project_type: value.project_type,
            outstanding_policy: value.verdict.is_err().then_some(value.typed),
            status: match &value.verdict {
                Ok(Allowed::Owner(at) | Allowed::Carried { at, .. }) => {
                    TicketDecision::Approved(*at)
                }
                Ok(_) => TicketDecision::Exempt,
                Err(Refused::Blocked(blockers)) => {
                    blockers.first().map_or(TicketDecision::Other, |id| {
                        TicketDecision::Blocked(id.clone())
                    })
                }
                Err(Refused::Verdict(Verdict::Missing | Verdict::Stale)) => TicketDecision::Waiting,
                Err(_) => TicketDecision::Other,
            },
            ticket_rule: match value.verdict {
                Ok(Allowed::Settings(settings)) => {
                    settings.why.ticket_exception.map(|exception| TicketRule {
                        exception,
                        snapshot: settings.ticket_rules,
                    })
                }
                _ => None,
            },
        }
    }
}

impl MergeInfo {
    pub(in crate::pulls) fn matches(&self, pull: &Pull) -> bool {
        self.url == pull.url && self.head == pull.head_ref_oid
    }
}

pub(in crate::pulls) struct Reader<'a> {
    path: Option<&'a OsStr>,
    started: Instant,
}

impl<'a> Reader<'a> {
    pub(in crate::pulls) fn new(path: Option<&'a OsStr>) -> Self {
        Self {
            path,
            started: Instant::now(),
        }
    }

    fn run<T: serde::de::DeserializeOwned>(
        &self,
        store: &Store<'_>,
        command: Command,
    ) -> Option<T> {
        let Ok(value) = serde_json::from_slice(&self.read(store, command, 524_288)?) else {
            return None;
        };
        Some(value)
    }

    fn read(&self, store: &Store<'_>, command: Command, limit: u64) -> Option<Vec<u8>> {
        // Bound the extra GitHub work per listing, not per pull or file page.
        let remaining = Duration::from_secs(12).checked_sub(self.started.elapsed())?;
        if remaining.is_zero() {
            return None;
        }
        let Ok(bytes) = forge::response(docket_platform::checkout::run(
            store.checkout(),
            self.path,
            remaining.min(Duration::from_secs(5)),
            limit,
            command,
        )) else {
            return None;
        };
        Some(bytes)
    }

    pub(in crate::pulls) fn evaluate(&self, store: &Store<'_>, pull: &Pull) -> MergeInfo {
        let typed = store.has_type_rule();
        let head = PullHead::new(&pull.head_ref_oid, &pull.head_ref_name, &pull.base_ref_name);
        let checks = pull.check_rollup();
        let evaluation = store.merge_evaluation(
            head,
            || {
                let checks = evaluate_checks(&checks);
                let base = if typed && checks == CheckStatus::Passed {
                    store
                        .target_branch()
                        .and_then(|branch| forge::compare_command(store.slug(), branch, head.oid))
                        .and_then(|command| self.read(store, command, 65_536))
                        .and_then(|bytes| compare_freshness(&bytes))
                        .unwrap_or(BaseFreshness::Unavailable)
                } else {
                    BaseFreshness::Unavailable
                };
                LiveCheck { checks, base }
            },
            || {
                if !typed {
                    return None;
                }
                let command = forge::base_ref_command(store.slug(), head.base)?;
                let bytes = self.read(store, command, 65_536)?;
                forge::base_ref_tip(&bytes, head.base)
            },
            &checks,
            || {
                if !typed {
                    return FileList::Unreadable.into();
                }
                self.read_changes(store, pull)
            },
        );
        let check_refusal = matches!(
            evaluation.verdict,
            Err(Refused::Verdict(
                Verdict::ChecksMissing
                    | Verdict::ChecksPending
                    | Verdict::ChecksFailed
                    | Verdict::BaseBehind
            ))
        );
        let mut info = MergeInfo::from(evaluation);
        // As in `ticket state`, checks can prevent a merge but do not reset an
        // exact approval clock or hide a dependency on a different pull.
        if check_refusal
            && let Ok(record) = store.provenance_pull(head.oid, head.branch, head.base)
            && let Ok(blockers) = store.open_blockers(head.branch)
        {
            info.status = blockers.into_iter().next().map_or_else(
                || TicketDecision::Approved(record.at()),
                TicketDecision::Blocked,
            );
        }
        info
    }

    fn read_changes<'p>(&self, store: &Store<'_>, pull: &'p Pull) -> PullChanges<'p> {
        read_changes(
            pull,
            || {
                self.run(
                    store,
                    forge::command(&["pr", "view", &pull.url, "--json", LIVE_FIELDS]),
                )
            },
            |page| {
                self.run(
                    store,
                    forge::pull_files_command(store.slug(), pull.number, page)?,
                )
            },
        )
        .map_or_else(
            || FileList::Unreadable.into(),
            |files| PullChanges {
                body: Some(&pull.body),
                files,
            },
        )
    }
}

const LIVE_FIELDS: &str =
    "url,state,headRefOid,headRefName,baseRefName,baseRefOid,body,changedFiles,statusCheckRollup";

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Live {
    url: String,
    state: String,
    head_ref_oid: String,
    head_ref_name: String,
    base_ref_name: String,
    base_ref_oid: String,
    body: String,
    changed_files: u64,
    status_check_rollup: Option<Vec<CheckRollup>>,
}

impl Live {
    fn matches(&self, pull: &Pull) -> bool {
        self.url == pull.url
            && self.state == "OPEN"
            && !self.base_ref_oid.is_empty()
            && self.base_ref_oid == pull.base_ref_oid
            && self.head_ref_oid == pull.head_ref_oid
            && self.head_ref_name == pull.head_ref_name
            && self.base_ref_name == pull.base_ref_name
            && self.body == *pull.body
    }
}

fn read_changes(
    pull: &Pull,
    mut live: impl FnMut() -> Option<Live>,
    page: impl FnMut(u64) -> Option<Vec<docket_core::pull::records::ChangedFile>>,
) -> Option<FileList> {
    let before = live().filter(|live| live.matches(pull))?;
    let files = FileList::read(Some(before.changed_files), page);
    // The files endpoint is not pinned to a SHA. Confirm the displayed refs and
    // metadata again at the end of pagination before interpreting any paths.
    (matches!(files, FileList::Complete(_)) && live() == Some(before)).then_some(files)
}

#[cfg(test)]
mod tests;
