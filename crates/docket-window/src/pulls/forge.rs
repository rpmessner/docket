pub(in crate::pulls) mod details;
mod image;
pub(super) mod merge_info;
mod row;
use super::{Duration, Path};
use docket_core::forge;
pub(super) use docket_core::forge::MAX_ROWS;
use docket_core::{
    forge::{Remote, Repo, mentions, pull_identity},
    owner_ops::pull_listing::{OpenPull, parse_open_pulls},
};
use docket_platform::checkout;
pub(super) use image::{fetch_image, immutable};
pub(super) use row::Pull;
use std::{
    ffi::OsStr,
    io::{self, Write as _},
};

pub(super) const HOST: &str = "GitHub";
const INVALID: &str = "Invalid gh response";

pub(super) fn heading(remote: &Remote) -> (String, Option<String>) {
    match remote {
        Remote::Missing => ("No remote".into(), None),
        Remote::Unsupported(host) => (format!("{host} is not supported yet ({HOST} only)"), None),
        Remote::Hosted(repo) => (format!("{} on {HOST} ↗", repo.slug()), Some(repo.pulls())),
    }
}

/// Called by the background model reader, independently of host availability.
pub(crate) fn checkout(root: &Path) -> Remote {
    checkout::remote_url(root).map_or(Remote::Missing, |url| Remote::parse(&url))
}

pub(super) fn repository_name(url: &str) -> Option<&str> {
    pull_identity(url)?.0.split_once('/').map(|(_, name)| name)
}

pub(super) type Listing = Result<Vec<Pull>, &'static str>;
fn into_pull(
    OpenPull {
        metadata,
        is_cross_repository,
        body,
        files,
        changed_files,
    }: OpenPull,
) -> Pull {
    let collision_files = docket_core::slots::collision::Footprint::from_forge(
        changed_files,
        files
            .iter()
            .map(|f| (f.path.as_str(), f.change_type.as_str())),
    );
    let mut added = std::collections::BTreeSet::new();
    let files = files
        .iter()
        .filter(|f| {
            matches!(
                f.change_type.as_str(),
                "ADDED" | "MODIFIED" | "RENAMED" | "COPIED"
            )
        })
        .filter_map(|f| {
            let id = f.path.strip_prefix("tickets/")?.strip_suffix(".md")?;
            if !docket_core::valid_id(id) {
                return None;
            }
            if f.change_type == "ADDED" {
                added.insert(id.to_owned());
            }
            Some(id.to_owned())
        })
        .collect();
    let ordered = [
        mentions(&metadata.head_ref_name),
        mentions(&metadata.title),
        mentions(&body),
        files,
    ];
    Pull {
        metadata,
        is_cross_repository,
        collision_files,
        screenshots: super::images::screenshot_count(&body),
        picture_source: docket_core::evidence::Source::PrAssets,
        body: body.into(),
        sources: super::Sources { ordered, added }.into(),
        evidence: super::design::Evidence::Unmarked,
        review: std::sync::Arc::default(),
        sent_back: None,
        sent_back_receipt: None,
        carried_from: None,
        explanation: docket_core::pull::receipt::RowExplanation::default(),
        merge_info: None,
    }
}

#[cfg(test)]
pub(super) fn parse(bytes: &[u8]) -> Listing {
    parse_open_pulls(bytes).map(|rows| rows.into_iter().map(into_pull).collect())
}

#[cfg(test)]
pub(super) fn fetch(repo: &Repo, root: &Path, path: Option<&OsStr>, timeout: Duration) -> Listing {
    list(repo, root, path, timeout, None)
}

pub(super) const LIMITED: &str = "GitHub rate limit reached.";

fn log_refusal(
    dir: io::Result<std::path::PathBuf>,
    repo: &Repo,
    refusal: &forge::refusal::Refusal,
    snapshot: Option<&forge::refusal::Snapshot>,
    refused: Option<String>,
) {
    let Ok(dir) = dir else {
        return;
    };
    let detail = docket_wire::Detail::GithubRefused {
        message: refusal.message.clone(),
        retry_after: refusal.retry_after,
        rate_limit: snapshot.map(forge::refusal::Snapshot::summary),
        refused,
    };
    if let Err(error) =
        docket_wire::journal::record(&dir, "pulls", Some(repo.slug().to_owned()), detail)
    {
        drop(writeln!(io::stderr(), "docket interaction log: {error}"));
    }
}

pub(super) fn list(
    repo: &Repo,
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: Option<(&super::throttle::RateLimit, bool)>,
) -> Listing {
    let attempt = match limit {
        Some((limit, manual)) => Some((limit, limit.begin(manual).ok_or(LIMITED)?)),
        None => None,
    };
    let output = checkout::run(
        root,
        path,
        timeout,
        forge::LIST_LIMIT,
        details::list_command(repo),
    );
    if let Some((limit, generation)) = attempt
        && let Ok(reply) = &output
        && !reply.status.success()
        && limit.observe(
            generation,
            &reply.stderr,
            || forge::refusal::snapshot(root, path),
            |refusal, snapshot| {
                log_refusal(
                    limit.journal(),
                    repo,
                    refusal,
                    snapshot,
                    forge::refusal::refused_bucket(root, path),
                );
            },
        )
    {
        return Err(LIMITED);
    }
    forge::response(output)
        .and_then(|bytes| parse_open_pulls(&bytes))
        .and_then(|mut rows| {
            details::complete(&mut rows, repo, root, |command| {
                let output = checkout::run(root, path, timeout, forge::LIST_LIMIT, command);
                if let Some((limit, generation)) = attempt
                    && let Ok(reply) = &output
                    && !reply.status.success()
                    && limit.observe(
                        generation,
                        &reply.stderr,
                        || forge::refusal::snapshot(root, path),
                        |refusal, snapshot| {
                            log_refusal(
                                limit.journal(),
                                repo,
                                refusal,
                                snapshot,
                                forge::refusal::refused_bucket(root, path),
                            );
                        },
                    )
                {
                    return Err(LIMITED);
                }
                forge::response(output)
            })
            .map(|()| rows.into_iter().map(into_pull).collect::<Vec<_>>())
        })
        .map(|mut rows| {
            if let Some((limit, generation)) = attempt {
                limit.success(generation);
            }
            let names = forge::advisory_checks(root);
            for pull in &mut rows {
                pull.classify(&names);
            }
            rows
        })
}

pub(super) fn record_observed_pins(repo: &Repo, root: &Path, rows: &[Pull]) {
    if let Err(error) = docket_core::pull::observations::record(
        root,
        repo,
        jiff::Timestamp::now(),
        rows.iter().filter_map(Pull::collision_pin),
    ) {
        drop(writeln!(
            io::stderr(),
            "docket pull observations for {}: {error}",
            repo.slug()
        ));
    }
}

fn run(
    root: &Path,
    path: Option<&OsStr>,
    timeout: Duration,
    limit: u64,
    args: &[&str],
) -> Result<Vec<u8>, &'static str> {
    forge::response(checkout::run(
        root,
        path,
        timeout,
        limit,
        forge::command(args),
    ))
}

pub(super) fn carried_head(
    store: &docket_core::pull::receipt::Store<'_>,
    pull: &Pull,
    path: Option<&OsStr>,
) -> Option<String> {
    use docket_core::pull::{
        receipt::{Allowed, BaseFreshness, CheckStatus, LiveCheck, PullHead, evaluate_checks},
        records::FileList,
    };
    let read = |command| {
        let Ok(bytes) = forge::response(checkout::run(
            store.checkout(),
            path,
            Duration::from_secs(10),
            65536,
            command,
        )) else {
            return None;
        };
        Some(bytes)
    };
    let head = PullHead::new(&pull.head_ref_oid, &pull.head_ref_name, &pull.base_ref_name);
    let checks = pull.check_rollup();
    let verdict = store.merge_verdict(
        head,
        || {
            let checks = evaluate_checks(&checks);
            let base = if checks == CheckStatus::Passed {
                store
                    .target_branch()
                    .and_then(|branch| forge::compare_command(store.slug(), branch, head.oid))
                    .and_then(read)
                    .and_then(|bytes| compare_freshness(&bytes))
                    .unwrap_or(BaseFreshness::Unavailable)
            } else {
                BaseFreshness::Unavailable
            };
            LiveCheck { checks, base }
        },
        || {
            let bytes = read(forge::base_ref_command(store.slug(), head.base)?)?;
            forge::base_ref_tip(&bytes, head.base)
        },
        &checks,
        // This display only consumes an owner carry, never a type or records-only allowance.
        || FileList::Unreadable,
    );
    match verdict {
        Ok(Allowed::Carried { head, .. }) => Some(head),
        _ => None,
    }
}

fn compare_freshness(bytes: &[u8]) -> Option<docket_core::pull::receipt::BaseFreshness> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Comparison {
        status: String,
        behind_by: u64,
        base_sha: String,
        merge_base_sha: String,
    }
    let Ok(compare) = serde_json::from_slice::<Comparison>(bytes) else {
        return None;
    };
    Some(docket_core::pull::receipt::evaluate_base_comparison(
        &compare.status,
        compare.behind_by,
        &compare.base_sha,
        &compare.merge_base_sha,
    ))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(super) enum Outcome {
    Open,
    Merged,
    Closed,
}

pub(super) fn ahead(
    root: &Path,
    path: Option<&OsStr>,
    url: &str,
    from: &str,
    to: &str,
) -> Option<u64> {
    let (slug, _) = pull_identity(url)?;
    let endpoint = format!("repos/{slug}/compare/{from}...{to}?per_page=1");
    let Ok(bytes) = run(
        root,
        path,
        Duration::from_secs(5),
        64,
        &[
            "api",
            "--hostname",
            "github.com",
            &endpoint,
            "--jq",
            ".ahead_by",
        ],
    ) else {
        return None;
    };
    let Ok(count) = serde_json::from_slice(&bytes) else {
        return None;
    };
    Some(count)
}

pub(super) fn outcome(
    root: &Path,
    path: Option<&OsStr>,
    url: &str,
) -> Result<Outcome, &'static str> {
    #[derive(serde::Deserialize)]
    struct View {
        state: Outcome,
    }
    let bytes = run(
        root,
        path,
        Duration::from_secs(12),
        1024 * 1024,
        &["pr", "view", url, "--json", "state"],
    )?;
    serde_json::from_slice::<View>(&bytes)
        .map(|v| v.state)
        .map_err(|_e| INVALID)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, process::Command};

    #[test]
    fn reports_an_observation_recording_failure_to_stderr() {
        const CHILD: &str = "DOCKET_OBSERVATION_FAILURE_TEST";
        if env::var_os(CHILD).is_some() {
            let remote = Remote::parse("https://github.com/demo/alpha");
            let sample = super::super::tests::SAMPLE.replace(
                r#""baseRefName":"main""#,
                r#""baseRefName":"main","baseRefOid":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","isCrossRepository":false"#,
            );
            record_observed_pins(
                remote.repo().unwrap(),
                Path::new("."),
                &parse(sample.as_bytes()).unwrap(),
            );
            return;
        }

        let scratch = tempfile::tempdir().unwrap();
        let checkout = scratch.path().join("checkout");
        fs::create_dir(&checkout).unwrap();
        let dir = scratch.path().join("docket/pull-observations/demo/alpha");
        fs::create_dir_all(&dir).unwrap();
        let row = dir.join("7.jsonl");
        fs::File::create(&row).unwrap().write_all(&[0xff]).unwrap();
        let failure = fs::read_to_string(&row).unwrap_err();
        let child = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "pulls::forge::tests::reports_an_observation_recording_failure_to_stderr",
            ])
            .env(CHILD, "1")
            .env("XDG_DATA_HOME", scratch.path())
            .current_dir(checkout)
            .output()
            .unwrap();
        let stderr = String::from_utf8(child.stderr).unwrap();
        assert!(
            child.status.success(),
            "{stderr}\n{}",
            String::from_utf8(child.stdout).unwrap()
        );
        assert!(
            stderr.contains(&format!(
                "docket pull observations for demo/alpha: {failure}"
            )),
            "{stderr:?}"
        );
    }
}
