mod records_guard;
pub(super) mod wording;
use crate::{CliError, output};
use docket_core::{
    coordinator::Config,
    forge,
    pull::{
        Approval,
        gate_record::Outcome,
        receipt::{
            Allowed, BaseFreshness, CheckRollup, CheckStatus, LiveCheck, PullChanges, PullHead,
            Refused, Store, Verdict, evaluate_base_comparison, evaluate_checks,
        },
        records::{ChangedFile, FileList},
    },
};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Write},
    process::ExitCode,
    time::Duration,
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Live {
    url: String,
    state: String,
    head_ref_oid: String,
    head_ref_name: String,
    base_ref_name: String,
    #[serde(default)]
    status_check_rollup: Option<Vec<CheckRollup>>,
    #[serde(default)]
    changed_files: Option<u64>,
    #[serde(default)]
    base_ref_oid: Option<String>,
    #[serde(default)]
    body: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BaseComparison {
    status: String,
    behind_by: u64,
    base_sha: String,
    merge_base_sha: String,
}

fn read_base_freshness(store: &Store<'_>, head: &str) -> BaseFreshness {
    let Some(branch) = store.target_branch() else {
        return BaseFreshness::ContainsLatest;
    };
    let Some(command) = forge::compare_command(store.slug(), branch, head) else {
        return BaseFreshness::Unavailable;
    };
    let Ok(bytes) = forge::response(docket_platform::checkout::run(
        store.checkout(),
        None,
        Duration::from_secs(10),
        65536,
        command,
    )) else {
        return BaseFreshness::Unavailable;
    };
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return BaseFreshness::Unavailable;
    }
    let Ok(cmp) = serde_json::from_slice::<BaseComparison>(&bytes) else {
        return BaseFreshness::Unavailable;
    };
    evaluate_base_comparison(
        &cmp.status,
        cmp.behind_by,
        &cmp.base_sha,
        &cmp.merge_base_sha,
    )
}

fn read_live_base_tip(store: &Store<'_>, branch: &str) -> Option<String> {
    let command = forge::base_ref_command(store.slug(), branch)?;
    let Ok(bytes) = forge::response(docket_platform::checkout::run(
        store.checkout(),
        None,
        Duration::from_secs(10),
        65536,
        command,
    )) else {
        return None;
    };
    forge::base_ref_tip(&bytes, branch)
}

/// docket-0my: the pull request's complete file list, page by page, never truncated.
fn read_files(store: &Store<'_>, url: &str, changed: Option<u64>) -> FileList {
    let Some((slug, number)) = forge::pull_identity(url) else {
        return FileList::Unreadable;
    };
    FileList::read(changed, |page| {
        let command = forge::pull_files_command(slug, number, page)?;
        let Ok(bytes) = forge::response(docket_platform::checkout::run(
            store.checkout(),
            None,
            Duration::from_secs(10),
            524_288,
            command,
        )) else {
            return None;
        };
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'[') {
            return None;
        }
        let Ok(files) = serde_json::from_slice::<Vec<ChangedFile>>(&bytes) else {
            return None;
        };
        Some(files)
    })
}

fn resolve(url: &str) -> Result<Store<'_>, Verdict> {
    let config = Config::read().map_err(|_error| Verdict::Unavailable)?;
    Store::resolve(url, &config)
}

/// Whether the owner's saved approval covers this head. Reads no forge.
pub(super) fn saved_approval(url: &str, head: &str) -> bool {
    resolve(url).is_ok_and(|store| store.check(head) == Verdict::OwnerApproved)
}

pub(super) fn checkout(url: &str) -> io::Result<()> {
    #[derive(Serialize)]
    struct Location<'a, T> {
        checkout: Option<&'a std::path::Path>,
        reason: T,
    }
    match resolve(url) {
        Err(reason) => output::json(&Location {
            checkout: None,
            reason,
        }),
        Ok(store) => {
            let checkout = store.tracked_checkout();
            output::json(&Location {
                checkout,
                reason: if checkout.is_some() {
                    "tracked"
                } else {
                    "watch_only"
                },
            })
        }
    }
}

// Best effort, like hold cleanup. Never wait for a window reply or let an
// absent or older window affect the live approval verdict.
fn notify_finished(url: &str) {
    let Ok(pid) = std::env::var_os("DOCKET_WINDOW_PID")
        .map(|s| s.to_string_lossy().parse())
        .transpose()
    else {
        return;
    };
    if let Ok((_, socket)) = docket_platform::control::connect(pid) {
        let request = docket_wire::Request::PullFinished(url.to_owned());
        drop(docket_wire::write(&socket, &request, &[]));
    }
}

struct Lookup {
    head: String,
    state: RunPullState,
    reason: Verdict,
    approved_at: Option<String>,
    // The earlier approved head, only with `ApprovalCarried`.
    approved_head: Option<String>,
    // The open blockers, only with `Blocked`.
    blockers: Option<Vec<String>>,
    // The resolution error behind `WorkBranchUnresolved`.
    detail: Option<String>,
    // The rule behind a followed project's answer: it let the merge through (`SettingsAllowed`) or
    // made it wait (`Missing`, `Stale`).
    why: Option<docket_core::rules::Why>,
}

/// One log line the first time GitHub refuses this process a read, with the quota
/// read once beside it. A merge check reads many times; later refusals add nothing.
fn log_refusal(store: &Store<'_>, stderr: &[u8]) {
    static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Some(refusal) = forge::refusal::parse(stderr) else {
        return;
    };
    if LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let Ok(dir) = docket_platform::journal_dir() else {
        return;
    };
    let snapshot = forge::refusal::snapshot(store.checkout(), None);
    drop(docket_wire::journal::record(
        &dir,
        "pull",
        Some(store.slug().to_owned()),
        docket_wire::Detail::GithubRefused {
            message: refusal.message,
            retry_after: refusal.retry_after,
            rate_limit: snapshot.map(|s| s.summary()),
            refused: forge::refusal::refused_bucket(store.checkout(), None),
        },
    ));
}

fn read_live(store: &Store<'_>, url: &str, fields: &str) -> Result<Live, Verdict> {
    read_live_with(store, url, fields, log_refusal)
}

fn read_live_with(
    store: &Store<'_>,
    url: &str,
    fields: &str,
    on_refusal: impl FnOnce(&Store<'_>, &[u8]),
) -> Result<Live, Verdict> {
    let command = forge::command(&["pr", "view", url, "--json", fields]);
    let output = docket_platform::checkout::run(
        store.checkout(),
        None,
        Duration::from_secs(10),
        524_288,
        command,
    );
    if let Ok(reply) = &output
        && !reply.status.success()
    {
        on_refusal(store, &reply.stderr);
    }
    let bytes = forge::response(output).map_err(|_error| Verdict::Unavailable)?;
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Verdict::Unavailable);
    }
    serde_json::from_slice(&bytes).map_err(|_error| Verdict::Unavailable)
}

pub(super) fn record_gate(
    root: &std::path::Path,
    args: &crate::args::Args<'_>,
) -> Result<(), CliError> {
    let &[url, head, result, ref commands @ ..] = args.words.as_slice() else {
        return Err(crate::usage("expected URL, head, pass or fail, and gate commands").into());
    };
    let outcome = match result {
        "pass" => Outcome::Pass,
        "fail" => Outcome::Fail,
        _ => return Err(crate::usage("gate result must be pass or fail").into()),
    };
    let refused = |reason| io::Error::other(message(reason));
    let store = resolve(url).map_err(refused)?;
    let live =
        read_live(&store, url, "url,state,headRefOid,headRefName,baseRefName").map_err(refused)?;
    if live.url != url || live.state != "OPEN" || live.head_ref_oid != head {
        return Err(
            crate::usage("the open pull request no longer matches the supplied head").into(),
        );
    }
    let path = store.record_gate(
        root,
        PullHead::new(head, &live.head_ref_name, &live.base_ref_name),
        outcome,
        commands,
    )?;
    if let Some((main, id)) = store.tracked_build_location(&live.head_ref_name)
        && crate::board_events::Card::load(&main, &id).is_ok_and(|card| card.is_some())
    {
        // Re-read the live verdict; a gate pass alone does not clear an approval wait.
        drop(lookup_pull(url, None, Some((head, outcome))));
    }
    if args.json {
        output::json(&path).map_err(CliError::Stdout)
    } else {
        writeln!(io::stdout().lock(), "{path}").map_err(CliError::Stdout)
    }
}

fn read_changes<'a>(store: &Store<'_>, url: &str, fields: &str, live: &'a Live) -> PullChanges<'a> {
    pinned_changes(store, live, || read_live(store, url, fields))
}

fn pinned_changes<'a>(
    store: &Store<'_>,
    live: &'a Live,
    reread: impl FnOnce() -> Result<Live, Verdict>,
) -> PullChanges<'a> {
    let url = &live.url;
    let files = read_files(store, url, live.changed_files);
    if store.has_type_rule()
        && matches!(files, FileList::Complete(_))
        // GitHub's files endpoint is not pinned to a SHA. Recheck the live head, target,
        // base tip, door, check status and count after pagination, before using its paths.
        && (live.base_ref_oid.is_none() || !reread().is_ok_and(|after| after == *live))
    {
        return FileList::Unreadable.into();
    }
    PullChanges {
        body: live.body.as_deref(),
        files,
    }
}

fn live_fields(store: &Store<'_>) -> &'static str {
    if store.has_type_rule() {
        "url,state,headRefOid,headRefName,baseRefName,statusCheckRollup,changedFiles,baseRefOid,body"
    } else if store.is_linked() {
        "url,state,headRefOid,headRefName,baseRefName,statusCheckRollup"
    } else if store.rules().records_merge().is_some() {
        "url,state,headRefOid,headRefName,baseRefName,statusCheckRollup,changedFiles"
    } else {
        "url,state,headRefOid,headRefName,baseRefName"
    }
}

fn live_check(store: &Store<'_>, live: &Live) -> LiveCheck {
    let rollup = live.status_check_rollup.as_deref().unwrap_or(&[]);
    let checks = evaluate_checks(rollup);
    let base = if checks == CheckStatus::Passed {
        read_base_freshness(store, &live.head_ref_oid)
    } else {
        BaseFreshness::Unavailable
    };
    LiveCheck { checks, base }
}

fn open_verdict(store: &Store<'_>, live: &Live, fields: &str) -> Result<Allowed, Refused> {
    verdict_with_changes(store, live, || read_changes(store, &live.url, fields, live))
}

fn verdict_with_changes<'a>(
    store: &Store<'_>,
    live: &Live,
    changes: impl FnOnce() -> PullChanges<'a>,
) -> Result<Allowed, Refused> {
    let rollup = live.status_check_rollup.as_deref().unwrap_or(&[]);
    let head = PullHead::new(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name);
    store.merge_verdict(
        head,
        || live_check(store, live),
        || read_live_base_tip(store, head.base),
        rollup,
        changes,
    )
}

/// Inspect exactly the head from the open listing, without finish messages,
/// refusal telemetry or hold cleanup.
pub(super) fn listed_verdict(
    config: &Config,
    row: &docket_core::owner_ops::pull_listing::OpenPull,
) -> Result<Allowed, Refused> {
    let p = &row.metadata;
    let store = Store::resolve(&p.url, config)?;
    let fields = live_fields(&store);
    let read = || read_live_with(&store, &p.url, fields, |_, _| {});
    let live = if store.has_type_rule() || store.rules().records_merge().is_some() {
        let live = read()?;
        if live.state != "OPEN"
            || live.url != p.url
            || live.head_ref_oid != p.head_ref_oid
            || live.head_ref_name != p.head_ref_name
            || live.base_ref_name != p.base_ref_name
            || live
                .base_ref_oid
                .as_ref()
                .is_some_and(|oid| oid != &p.base_ref_oid)
        {
            return Err(Verdict::Unavailable.into());
        }
        live
    } else {
        Live {
            url: p.url.clone(),
            state: "OPEN".into(),
            head_ref_oid: p.head_ref_oid.clone(),
            head_ref_name: p.head_ref_name.clone(),
            base_ref_name: p.base_ref_name.clone(),
            status_check_rollup: Some(p.check_rollup()),
            changed_files: None,
            base_ref_oid: None,
            body: None,
        }
    };
    let head = PullHead::new(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name);
    let allowed = match verdict_with_changes(&store, &live, || pinned_changes(&store, &live, read))
    {
        Err(
            refused @ Refused::Verdict(
                Verdict::ChecksMissing
                | Verdict::ChecksPending
                | Verdict::ChecksFailed
                | Verdict::BaseBehind,
            ),
        ) => {
            // Checks and retesting can prevent the merge, but cannot undo an
            // exact owner approval of the listed head or restart its clock.
            let provenance = store
                .provenance_pull(head.oid, head.branch, head.base)
                .map_err(|_no_exact_approval| refused)?;
            let blockers = store.open_blockers(head.branch)?;
            if !blockers.is_empty() {
                return Err(Refused::Blocked(blockers));
            }
            Allowed::Owner(provenance.at())
        }
        other => other?,
    };
    if store.review_skipped(head, || {
        let Ok(facts) = facts_with_changes(&store, &live, || pinned_changes(&store, &live, read))
        else {
            return None;
        };
        Some(facts)
    }) {
        return Err(Verdict::ReviewSkipped.into());
    }
    Ok(allowed)
}

/// What the typed route read about an open pull request, as facts for `rules::answer`.
/// A pull request that cannot be read leaves every fact unreadable, which counts as a match.
pub(super) fn rule_facts(url: &str) -> Result<docket_core::rules::Pull, Verdict> {
    let store = resolve(url)?;
    let fields = live_fields(&store);
    let live = read_live(&store, url, fields)?;
    if live.url != url {
        return Err(Verdict::WrongPull);
    }
    if live.state != "OPEN" {
        return Err(Verdict::Closed);
    }
    facts_of(&store, &live, fields)
}

/// Facts for install rules after confirming that the requested head actually merged.
pub(super) fn merged_facts(url: &str, pin: &str) -> Result<docket_core::rules::Pull, Verdict> {
    let store = resolve(url)?;
    let fields = live_fields(&store);
    let live = read_live(&store, url, fields)?;
    if live.url != url || live.state != "MERGED" || live.head_ref_oid != pin {
        return Err(Verdict::Unavailable);
    }
    facts_of(&store, &live, fields)
}

fn facts_of(
    store: &Store<'_>,
    live: &Live,
    fields: &str,
) -> Result<docket_core::rules::Pull, Verdict> {
    facts_with_changes(store, live, || read_changes(store, &live.url, fields, live))
}

fn facts_with_changes<'a>(
    store: &Store<'_>,
    live: &Live,
    changes: impl Fn() -> PullChanges<'a>,
) -> Result<docket_core::rules::Pull, Verdict> {
    let head = PullHead::new(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name);
    if let Some(facts) = store.followed_pull_facts(head, &changes) {
        return facts;
    }
    let rollup = live.status_check_rollup.as_deref().unwrap_or(&[]);
    Ok(store
        .merge_evaluation(
            head,
            || live_check(store, live),
            || read_live_base_tip(store, head.base),
            rollup,
            changes,
        )
        .typed
        .facts())
}

/// Read the verdict without the ordinary CLI lookup's finish notices or hold cleanup.
/// Never interpret a verdict for a different listed head as an invitation to approve.
pub(super) fn inbox_needs_approval(
    store: &Store<'_>,
    row: &docket_core::owner_ops::pull_listing::PullMetadata,
) -> Result<bool, Verdict> {
    if store
        .provenance_pull(&row.head_ref_oid, &row.head_ref_name, &row.base_ref_name)
        .is_ok()
    {
        return Ok(false);
    }
    let fields = live_fields(store);
    let live = if store.has_type_rule() || store.rules().records_merge().is_some() {
        let live = read_live(store, &row.url, fields)?;
        if live.url != row.url
            || live.head_ref_oid != row.head_ref_oid
            || live.head_ref_name != row.head_ref_name
            || live.base_ref_name != row.base_ref_name
            || live
                .base_ref_oid
                .as_ref()
                .is_some_and(|oid| oid != &row.base_ref_oid)
        {
            return Err(Verdict::Unavailable);
        }
        live
    } else {
        // The open listing already pins all inputs used by the ordinary verdict.
        Live {
            url: row.url.clone(),
            state: "OPEN".into(),
            head_ref_oid: row.head_ref_oid.clone(),
            head_ref_name: row.head_ref_name.clone(),
            base_ref_name: row.base_ref_name.clone(),
            status_check_rollup: Some(row.check_rollup()),
            changed_files: None,
            base_ref_oid: None,
            body: None,
        }
    };
    match live.state.as_str() {
        "CLOSED" | "MERGED" => return Ok(false),
        "OPEN" => (),
        _ => return Err(Verdict::Unavailable),
    }
    match open_verdict(store, &live, fields) {
        Ok(_) | Err(Refused::Blocked(_)) => Ok(false),
        Err(Refused::Verdict(Verdict::Missing | Verdict::Stale)) => Ok(true),
        Err(Refused::Verdict(reason)) => Err(reason),
    }
}

struct RunPull<'a> {
    root: &'a std::path::Path,
    project: &'a str,
    ticket: &'a str,
    initial_pin: Option<&'a str>,
    checks: &'a [String],
}

pub(super) enum RunPullState {
    Open,
    Closed,
    Merged { owner_approved: bool },
}

pub(super) struct RunVerdict {
    pub head: String,
    pub state: RunPullState,
    pub approved: bool,
}

pub(super) fn for_run(
    root: &std::path::Path,
    project: &str,
    ticket: &str,
    url: &str,
    initial_pin: Option<&str>,
    checks: &[String],
) -> Result<RunVerdict, Verdict> {
    let lookup = lookup_pull(
        url,
        Some(&RunPull {
            root,
            project,
            ticket,
            initial_pin,
            checks,
        }),
        None,
    )?;
    Ok(RunVerdict {
        head: lookup.head,
        state: lookup.state,
        approved: is_approved(lookup.reason),
    })
}

// A records round uses the same guard verdict, but cannot move a work card,
// retire its holds, or publish gate evidence for any work pull.
pub(super) fn records_for_run(
    root: &std::path::Path,
    url: &str,
    commit: &str,
) -> Result<docket_wire::connect::AnswerOutcome, Verdict> {
    use docket_wire::connect::AnswerOutcome;
    let store = resolve(url)?;
    verify_run_checkout(&store, root)?;
    let fields = if store.has_type_rule() {
        live_fields(&store)
    } else {
        "url,state,headRefOid,headRefName,baseRefName,statusCheckRollup,changedFiles,baseRefOid"
    };
    let live = read_live(&store, url, fields)?;
    if live.url != url {
        return Err(Verdict::WrongPull);
    }
    if live.head_ref_oid != commit || matches!(live.state.as_str(), "CLOSED" | "MERGED") {
        return Ok(AnswerOutcome::OutOfDate);
    }
    if live.state != "OPEN" {
        return Err(Verdict::Unavailable);
    }
    let changes = std::cell::LazyCell::new(|| read_changes(&store, url, fields, &live));
    if !matches!(
        reviewed_open_verdict(&store, &live, || PullChanges {
            body: changes.body,
            files: changes.files.clone(),
        }),
        Ok(Allowed::Records)
    ) {
        return Ok(AnswerOutcome::Unanswered);
    }
    // The files API reads the PR, not a SHA. Pin both sides of that diff
    // across pagination, even for projects without typed merge rules.
    if live.base_ref_oid.is_none() {
        return Err(Verdict::Unavailable);
    }
    let FileList::Complete(files) = &changes.files else {
        return Err(Verdict::Unavailable);
    };
    if records_guard::overlaps_open_review(&store, url, files)? {
        return Ok(AnswerOutcome::Unanswered);
    }
    if read_live(&store, url, fields)? != live {
        return Ok(AnswerOutcome::OutOfDate);
    }
    Ok(AnswerOutcome::Approved)
}

fn verify_run_checkout(store: &Store<'_>, root: &std::path::Path) -> Result<(), Verdict> {
    let tracked = store.tracked_checkout().ok_or(Verdict::WrongPull)?;
    let main = |path: &std::path::Path| {
        docket_core::Repository::main_checkout(path).map_err(|_error| Verdict::Unavailable)
    };
    if main(tracked)? == main(root)? {
        Ok(())
    } else {
        Err(Verdict::WrongPull)
    }
}

fn reviewed_open_verdict<'a>(
    store: &Store<'_>,
    live: &Live,
    changes: impl Fn() -> PullChanges<'a>,
) -> Result<Allowed, Refused> {
    let allowed = verdict_with_changes(store, live, &changes)?;
    // Review skipped as not risky is now risky here. No approval overrides it.
    let head = PullHead::new(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name);
    if store.review_skipped(head, || {
        let Ok(facts) = facts_with_changes(store, live, changes) else {
            return None;
        };
        Some(facts)
    }) {
        Err(Verdict::ReviewSkipped.into())
    } else {
        Ok(allowed)
    }
}

fn lookup(url: &str) -> Result<Lookup, Verdict> {
    lookup_pull(url, None, None)
}

fn lookup_pull(
    url: &str,
    run: Option<&RunPull<'_>>,
    recorded_gate: Option<(&str, Outcome)>,
) -> Result<Lookup, Verdict> {
    let mut store = resolve(url)?;
    let fields = live_fields(&store);
    let started = std::time::SystemTime::now();
    let live = read_live(&store, url, fields)?;
    if live.url != url {
        return Err(Verdict::WrongPull);
    }
    if let Some(run) = run {
        verify_run_checkout(&store, run.root)?;
        let ticket =
            docket_core::pull::recorded::branch_ticket_id(&live.head_ref_name, run.project);
        if ticket.as_deref() != Some(run.ticket) {
            return Err(Verdict::WrongPull);
        }
    }
    let mut recorded_gate = recorded_gate;
    if let Some(run) = run.filter(|run| !run.checks.is_empty())
        && live.state == "OPEN"
        && run.initial_pin == Some(live.head_ref_oid.as_str())
    {
        let head = PullHead::new(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name);
        let commands: Vec<_> = run.checks.iter().map(String::as_str).collect();
        store
            .record_run_gate(run.root, head, &commands)
            .map_err(|_error| Verdict::Unavailable)?;
        recorded_gate = run.initial_pin.map(|pin| (pin, Outcome::Pass));
    }
    let mut blockers = None;
    let mut why = None;
    let (reason, approved_at, approved_head) = match live.state.as_str() {
        "OPEN" => {
            match reviewed_open_verdict(&store, &live, || read_changes(&store, url, fields, &live))
            {
                Ok(Allowed::Owner(at)) => (Verdict::OwnerApproved, Some(at.to_string()), None),
                Ok(Allowed::Carried { head, at }) => {
                    (Verdict::ApprovalCarried, Some(at.to_string()), Some(head))
                }
                Ok(Allowed::Records) if run.is_some() => return Err(Verdict::RecordsOnly),
                Ok(Allowed::Records) => (Verdict::RecordsOnly, None, None),
                Ok(Allowed::Personal) => (Verdict::TypePersonal, None, None),
                Ok(Allowed::Prototyping) => (Verdict::TypePrototyping, None, None),
                Ok(Allowed::Settings(allowed)) => {
                    why = Some(allowed.why);
                    (Verdict::SettingsAllowed, None, None)
                }
                Err(Refused::Blocked(open)) => {
                    blockers = Some(open);
                    (Verdict::Blocked, None, None)
                }
                Err(Refused::Verdict(reason)) => {
                    if matches!(reason, Verdict::Missing | Verdict::Stale) {
                        // A followed project says which setting made this wait.
                        let head = PullHead::new(
                            &live.head_ref_oid,
                            &live.head_ref_name,
                            &live.base_ref_name,
                        );
                        why = store
                            .settings_waiting(head, || read_changes(&store, url, fields, &live));
                    }
                    (reason, None, None)
                }
            }
        }
        "CLOSED" | "MERGED" => {
            notify_finished(url);
            (Verdict::Closed, None, None)
        }
        _ => return Err(Verdict::Unavailable),
    };
    if run
        .and_then(|r| r.initial_pin)
        .is_none_or(|pin| pin == live.head_ref_oid)
    {
        project_board_pull(&store, &live, reason, started, recorded_gate);
    }
    let detail = if reason == Verdict::WorkBranchUnresolved {
        store.rules().error().map(str::to_owned)
    } else if reason == Verdict::Unrecorded && !store.is_linked() {
        // Unlinked work branches read records from their own ref; say which one.
        store
            .rules()
            .work_branch()
            .map(|branch| format!("Recorded pulls are read from work branch {branch:?}."))
    } else {
        blockers
            .as_ref()
            .map(|open| format!("waiting on {}", open.join(", ")))
    };
    Ok(Lookup {
        state: pull_state(&store, &live, run.is_some()),
        head: live.head_ref_oid,
        reason,
        approved_at,
        approved_head,
        blockers,
        detail,
        why,
    })
}

// Keep this projection separate from the guard's verdict and JSON contract.
fn project_board_pull(
    store: &Store<'_>,
    live: &Live,
    reason: Verdict,
    started: std::time::SystemTime,
    recorded_gate: Option<(&str, Outcome)>,
) {
    use crate::board_events::{self, PullEvent};
    if !live
        .head_ref_oid
        .as_bytes()
        .iter()
        .all(u8::is_ascii_hexdigit)
        || live.head_ref_oid.len() != 40
        || !live
            .head_ref_oid
            .as_bytes()
            .iter()
            .any(|byte| *byte != b'0')
    {
        return;
    }
    let (Some((root, id)), Ok(at)) = (
        store.tracked_build_location(&live.head_ref_name),
        jiff::Timestamp::try_from(started),
    ) else {
        return;
    };
    let event = match live.state.as_str() {
        "MERGED" => PullEvent::Merged,
        "CLOSED" => PullEvent::Closed,
        _ => {
            let gate = recorded_gate
                .filter(|(head, _)| *head == live.head_ref_oid)
                .map(|(_, outcome)| outcome);
            if gate == Some(Outcome::Fail) {
                PullEvent::GateFailed
            } else {
                PullEvent::Open {
                    verdict: reason,
                    gate_passed: gate == Some(Outcome::Pass),
                }
            }
        }
    };
    board_events::warn(
        &id,
        board_events::observe_pull(&root, &id, &live.url, event, at),
    );
}

// This accounts for a completed merge; it cannot authorize a new one.
fn pull_state(store: &Store<'_>, live: &Live, for_run: bool) -> RunPullState {
    match live.state.as_str() {
        "OPEN" => RunPullState::Open,
        "MERGED" => RunPullState::Merged {
            owner_approved: for_run
                && store
                    .provenance_pull(&live.head_ref_oid, &live.head_ref_name, &live.base_ref_name)
                    .is_ok(),
        },
        _ => RunPullState::Closed,
    }
}

#[derive(Serialize)]
struct Report<'a> {
    version: u8,
    pull: &'a str,
    head: Option<String>,
    approved: bool,
    approved_at: Option<String>,
    reason: Verdict,
    // docket-p9m.8: present only with `approval_carried`, so other answers keep their key set.
    #[serde(skip_serializing_if = "Option::is_none")]
    approved_head: Option<String>,
    // docket-p9m.10: present only with `blocked`.
    #[serde(skip_serializing_if = "Option::is_none")]
    blockers: Option<Vec<String>>,
    // docket-n0r.3: the setting, its value and the risks behind a followed project's answer. Shown
    // only in the human text: the merge guard accepts exactly the keys above.
    #[serde(skip)]
    why: Option<docket_core::rules::Why>,
}

pub(super) fn show(url: &str, json: bool) -> Result<ExitCode, CliError> {
    let (head, reason, approved_at, approved_head, blockers, detail, why) = match lookup(url) {
        Ok(found) => (
            Some(found.head),
            found.reason,
            found.approved_at,
            found.approved_head,
            found.blockers,
            found.detail,
            found.why,
        ),
        Err(reason) => (None, reason, None, None, None, None, None),
    };
    let verdict = Report {
        version: 1,
        pull: url,
        head,
        approved: is_approved(reason),
        approved_at,
        reason,
        approved_head,
        blockers,
        why,
    };
    if json {
        output::json(&verdict)
    } else {
        let mut out = io::stdout().lock();
        if let Some(record) = Approval::read(url)? {
            writeln!(out, "{url}: legacy window approval at {}", record.at)
                .map_err(CliError::Stdout)?;
        }
        if matches!(
            reason,
            Verdict::RecordsOnly
                | Verdict::TypePersonal
                | Verdict::TypePrototyping
                | Verdict::SettingsAllowed
        ) {
            writeln!(
                out,
                "{url}: Allowed without owner approval for {}: {}",
                verdict.head.as_deref().unwrap_or_default(),
                allowance_message(reason, verdict.why.as_ref())
            )?;
            write_why(&mut out, verdict.why.as_ref())?;
            Ok(())
        } else if let Some(approved) = verdict.approved_head.as_deref() {
            writeln!(
                out,
                "{url}: Approved by owner for {approved}, carried to {}: {}",
                verdict.head.as_deref().unwrap_or_default(),
                message(reason)
            )
        } else if verdict.approved {
            writeln!(
                out,
                "{url}: Approved by owner for {}",
                verdict.head.as_deref().unwrap_or_default()
            )
        } else if let Some(detail) = detail {
            writeln!(out, "{url}: Not approved: {}: {detail}", message(reason))
        } else {
            writeln!(out, "{url}: Not approved: {}", message(reason))?;
            write_why(&mut out, verdict.why.as_ref())
        }
    }
    .map_err(CliError::Stdout)?;
    Ok(
        if matches!(
            reason,
            Verdict::OwnerApproved
                | Verdict::ApprovalCarried
                | Verdict::RecordsOnly
                | Verdict::TypePersonal
                | Verdict::TypePrototyping
                | Verdict::SettingsAllowed
                | Verdict::Missing
                | Verdict::Stale
                | Verdict::Blocked
                | Verdict::ReviewSkipped
                | Verdict::ReleaseBranch
                | Verdict::WrongTarget
                | Verdict::Unrecorded
                | Verdict::WorkBranchUnresolved
                | Verdict::ChecksMissing
                | Verdict::ChecksPending
                | Verdict::ChecksFailed
                | Verdict::BaseBehind
                | Verdict::Closed
                | Verdict::Unconfigured
        ) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        },
    )
}

pub(super) fn verify(words: &[&str], json: bool) -> Result<ExitCode, CliError> {
    use docket_core::design_review::{Designs, Gap};

    #[derive(Serialize)]
    struct Verification {
        version: u8,
        complete: bool,
        gaps: Vec<Gap>,
    }

    let designs = Designs::load(&std::env::current_dir()?)?;
    let review = match words {
        [line] => designs.verify_design(line),
        [path, base, head, tickets @ ..] => {
            designs.check_body(&std::fs::read_to_string(path)?, base, head, tickets)
        }
        _ => return Err(crate::usage("wrong number of arguments").into()),
    };
    let complete = review.gaps.is_empty();
    // Propagate I/O errors: main treats a broken CliError::Stdout as success,
    // which would turn a failed verification into a successful exit.
    if json {
        output::json(&Verification {
            version: 1,
            complete,
            gaps: review.gaps,
        })?;
    } else {
        let mut out = io::stdout().lock();
        if complete {
            writeln!(out, "Design evidence complete.")?;
        }
        for gap in review.gaps {
            writeln!(out, "{gap}")?;
        }
    }
    Ok(if complete {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Whether the verdict lets the merge through.
pub(super) fn is_approved(reason: Verdict) -> bool {
    matches!(
        reason,
        Verdict::OwnerApproved
            | Verdict::ApprovalCarried
            | Verdict::RecordsOnly
            | Verdict::TypePersonal
            | Verdict::TypePrototyping
            | Verdict::SettingsAllowed
    )
}

fn allowance_message(reason: Verdict, why: Option<&docket_core::rules::Why>) -> &'static str {
    if why.is_some_and(|why| why.ticket_exception.is_some()) {
        "a ticket rule allows it at this head"
    } else {
        message(reason)
    }
}

/// The rule behind a followed project's answer, one line under the verdict.
fn write_why(out: &mut impl Write, why: Option<&docket_core::rules::Why>) -> io::Result<()> {
    let Some(why) = why else {
        return Ok(());
    };
    let risks: Vec<String> = why.risks.iter().map(|r| format!("{:?}", r.risk)).collect();
    if let Some(exception) = why.ticket_exception {
        use docket_core::rules::exception::{Actor, Field};
        let actor = match exception.by {
            Actor::Agent => "an agent",
            Actor::Owner => "the owner",
        };
        let rule = if exception.choice.field() == Field::Review {
            "Review"
        } else {
            "Approve"
        };
        write!(
            out,
            "  {rule} is set to {} by a ticket exception from {actor}",
            why.value
        )?;
    } else {
        write!(out, "  Approve is set to {}", why.value)?;
    }
    if !risks.is_empty() {
        write!(out, "; checked: {}", risks.join(", "))?;
    }
    writeln!(out)
}

pub(super) fn message(reason: Verdict) -> &'static str {
    match reason {
        Verdict::OwnerApproved => "approved by owner",
        Verdict::RecordsOnly => {
            "records only: every change is under tickets/ or builds/ and required checks pass"
        }
        Verdict::ApprovalCarried => "every commit since is a clean merge of the base branch",
        Verdict::TypePersonal => "personal rule: gate and clean review at this head",
        Verdict::TypePrototyping => "prototyping rule: build and tests passed at this head",
        Verdict::SettingsAllowed => "the project's approval setting allows it at this head",
        Verdict::Missing => "no approval record",
        Verdict::Stale => "head changed",
        Verdict::Blocked => "the pull request's ticket waits on an open ticket",
        Verdict::ReviewSkipped => {
            "review was skipped as not risky, but it applies at this pull request: run review first"
        }
        Verdict::Closed => "pull request is not open",
        Verdict::Unconfigured => "no configured checkout for this pull request",
        Verdict::Unavailable => "could not read the checkout, live head or approval record",
        Verdict::Malformed => "invalid approval record",
        Verdict::UnsupportedVersion => "unsupported approval version",
        Verdict::WrongPull => "pull request URL does not match",
        Verdict::ReleaseBranch => "release branch: managed on GitHub by the owner",
        Verdict::WrongTarget => "target branch does not match the work branch",
        Verdict::Unrecorded => "pull request was not recorded by docket",
        Verdict::WorkBranchUnresolved => "could not resolve the work branch",
        Verdict::ChecksMissing => "no passing checks for this head",
        Verdict::ChecksPending => "checks are still running",
        Verdict::ChecksFailed => "checks did not pass",
        Verdict::BaseBehind => "pull request does not include the latest work branch",
        Verdict::NotOwner => "not approved by the owner",
        Verdict::NotWindow => "approval did not come from the window",
        Verdict::Ambiguous => "conflicting checkouts or approval records",
    }
}
