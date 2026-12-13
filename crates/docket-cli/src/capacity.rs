use crate::{Args, CliError, output, usage};
use docket_core::{
    Repository,
    capacity::{Capacity, Limits},
    herdr,
};
use serde::Serialize;
use std::{
    env,
    io::{self, Write},
};

#[derive(Serialize)]
struct Report<'a> {
    #[serde(flatten)]
    capacity: Capacity,
    ids: Option<Vec<String>>,
    status: &'static str,
    next: Vec<&'a str>,
}

pub(super) fn read(repo: &Repository, json: bool) -> Result<(), CliError> {
    let limits = Limits::read(&docket_platform::window_config()?)?;
    let (ids, status) = match herdr::live_builds() {
        Ok(ids) => (Some(ids), "available"),
        Err(_unavailable) => (None, "running count unknown"),
    };
    let capacity = limits.capacity(repo.prefix(), repo.repo_limit, ids.as_deref());
    let status = match capacity.remaining {
        Some(0) => "limit reached",
        None if ids.is_some() => "no limit configured",
        _ => status,
    };
    let next = ids.as_ref().map_or_else(Vec::new, |live| {
        let labels = live.iter().cloned().collect();
        repo.ready_go_with_live(None, None, Some(&labels))
            .into_iter()
            .take(capacity.remaining.unwrap_or(usize::MAX))
            .map(|ticket| ticket.id.as_str())
            .collect()
    });
    if json {
        output::json(&Report {
            capacity,
            ids,
            status,
            next,
        })
    } else {
        let mut out = io::stdout().lock();
        let count =
            |value: Option<usize>| value.map_or_else(|| "unknown".into(), |n| n.to_string());
        let limit = |value: Option<u32>| {
            value.map_or_else(|| "no limit configured".into(), |n| n.to_string())
        };
        writeln!(
            out,
            "Builds: {} / {}. Repo: {} / {}.",
            count(capacity.running),
            limit(capacity.limit),
            count(capacity.repo_running),
            limit(capacity.repo_limit)
        )?;
        if let Some(ids) = ids {
            writeln!(out, "Running: {}", ids.join(", "))?;
            writeln!(
                out,
                "Remaining: {}",
                capacity
                    .remaining
                    .map_or_else(|| "unlimited".into(), |n| n.to_string())
            )?;
        } else {
            writeln!(
                out,
                "Herdr unavailable. Remaining slots unknown; wait before dispatch."
            )?;
        }
        writeln!(out, "Next: {}", next.join(", "))
    }
    .map_err(CliError::Stdout)
}

pub(super) fn set(args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("Only the owner may change build limits. Use --owner.").into());
    }
    let value = match (args.words.as_slice(), args.options.contains_key("--clear")) {
        ([], true) => None,
        ([number], false) => Some(
            number
                .parse::<u32>()
                .map_err(|_error| usage("expected a nonnegative integer"))?,
        ),
        _ => return Err(usage("give one limit or --clear").into()),
    };
    let prefix = if args.options.contains_key("--repo") {
        let mut repo = Repository::load(&Repository::discover(&env::current_dir()?)?)?;
        let prefix = repo
            .prefix()
            .ok_or_else(|| usage("no unique repo prefix"))?
            .to_owned();
        repo.set_repo_limit(value, Some(docket_core::Role::Owner))?;
        Some(prefix)
    } else {
        Limits::set_global(&docket_platform::window_config()?, value)?;
        None
    };
    if args.json {
        #[derive(Serialize)]
        struct Updated {
            prefix: Option<String>,
            limit: Option<u32>,
        }
        output::json(&Updated {
            prefix,
            limit: value,
        })
    } else {
        writeln!(
            io::stdout().lock(),
            "Build limit ({}): {}",
            prefix.as_deref().unwrap_or("global"),
            value.map_or_else(|| "no limit configured".into(), |n| n.to_string())
        )
    }
    .map_err(CliError::Stdout)
}
