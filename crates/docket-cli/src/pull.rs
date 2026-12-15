pub(super) mod wording;
use crate::{CliError, output};
use docket_core::{
    coordinator::Config,
    forge,
    pull::{
        Approval,
        receipt::{Store, Verdict},
    },
};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Write},
    process::ExitCode,
    time::Duration,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Live {
    url: String,
    state: String,
    head_ref_oid: String,
}

fn resolve(url: &str) -> Result<Store<'_>, Verdict> {
    let config = Config::read().map_err(|_error| Verdict::Unavailable)?;
    Store::resolve(url, &config)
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

fn lookup(url: &str) -> Result<(String, Verdict), Verdict> {
    let store = resolve(url)?;
    let command = forge::command(&["pr", "view", url, "--json", "url,state,headRefOid"]);
    let started = std::time::SystemTime::now();
    let bytes = forge::response(docket_platform::checkout::run(
        store.checkout(),
        None,
        Duration::from_secs(10),
        65536,
        command,
    ))
    .map_err(|_error| Verdict::Unavailable)?;
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Verdict::Unavailable);
    }
    let live: Live = serde_json::from_slice(&bytes).map_err(|_error| Verdict::Unavailable)?;
    if live.url != url {
        return Err(Verdict::WrongPull);
    }
    let reason = match live.state.as_str() {
        "OPEN" => store.check(&live.head_ref_oid),
        "CLOSED" | "MERGED" => {
            let _cleanup =
                docket_core::Repository::retire_pull_holds(store.checkout(), url, started);
            Verdict::Closed
        }
        _ => return Err(Verdict::Unavailable),
    };
    Ok((live.head_ref_oid, reason))
}

#[derive(Serialize)]
struct Report<'a> {
    version: u8,
    pull: &'a str,
    head: Option<String>,
    approved: bool,
    reason: Verdict,
}

pub(super) fn show(url: &str, json: bool) -> Result<ExitCode, CliError> {
    let (head, reason) = match lookup(url) {
        Ok((head, reason)) => (Some(head), reason),
        Err(reason) => (None, reason),
    };
    let verdict = Report {
        version: 1,
        pull: url,
        head,
        approved: reason == Verdict::OwnerApproved,
        reason,
    };
    if json {
        output::json(&verdict)
    } else {
        let mut out = io::stdout().lock();
        if let Some(record) = Approval::read(url)? {
            writeln!(out, "{url}: legacy window approval at {}", record.at)
                .map_err(CliError::Stdout)?;
        }
        if verdict.approved {
            writeln!(
                out,
                "{url}: Approved by owner for {}",
                verdict.head.as_deref().unwrap_or_default()
            )
        } else {
            writeln!(out, "{url}: Not approved: {}", message(reason))
        }
    }
    .map_err(CliError::Stdout)?;
    Ok(
        if matches!(
            reason,
            Verdict::OwnerApproved
                | Verdict::Missing
                | Verdict::Stale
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

fn message(reason: Verdict) -> &'static str {
    match reason {
        Verdict::OwnerApproved => "approved by owner",
        Verdict::Missing => "no approval record",
        Verdict::Stale => "head changed",
        Verdict::Closed => "pull request is not open",
        Verdict::Unconfigured => "no configured checkout for this pull request",
        Verdict::Unavailable => "could not read the checkout, live head or approval record",
        Verdict::Malformed => "invalid approval record",
        Verdict::UnsupportedVersion => "unsupported approval version",
        Verdict::WrongPull => "pull request URL does not match",
        Verdict::NotOwner => "not approved by the owner",
        Verdict::NotWindow => "approval did not come from the window",
        Verdict::Ambiguous => "conflicting checkouts or approval records",
    }
}
