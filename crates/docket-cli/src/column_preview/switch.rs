use super::{Args, CliError, Column, Config, Repository, Timestamp, inputs, output, report, usage};
use docket_core::{
    CutoverRow, Role,
    slots::{history::History, reading::pending_launches},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write as _},
    path::Path,
    time::Duration,
};

fn json_file<T: serde::de::DeserializeOwned>(path: &str) -> io::Result<T> {
    serde_json::from_slice(&fs::read(path)?).map_err(|error| usage(&format!("{path}: {error}")))
}

pub(crate) fn run(root: &Path, args: &Args<'_>) -> Result<(), CliError> {
    if !args.options.contains_key("--owner") {
        return Err(usage("only the owner can switch a project; pass --owner").into());
    }
    if !args.options.contains_key("--legacy-stopped") {
        return Err(usage("stop legacy launchers and let pending launches settle, then confirm with --legacy-stopped").into());
    }
    let [file] = args.words.as_slice() else {
        return Err(usage("provide a saved column preview --json file").into());
    };
    let reviewed = fs::read(file)?;
    let answers: BTreeMap<String, Column> = args
        .options
        .get("--resolve")
        .map_or_else(|| Ok(BTreeMap::new()), |path| json_file(path))?;
    let config = Config::read()?;
    let main = Repository::main_checkout(root)?;
    if main != root {
        return Err(usage("switch from the main checkout").into());
    }
    let history = History::new(&docket_platform::data_dir()?);
    let _lock = history.lock(Duration::from_secs(15))?;
    let repo = Repository::load_for_column_preview(root, &config.repos)?;
    if repo.board_active() {
        return Err(usage("this project already uses the board").into());
    }
    let inputs = inputs(&repo, &config, &main);
    let report = report(&inputs);
    if inputs.builds.is_none() || inputs.pulls.is_none() || inputs.asks.unreadable {
        return Err(usage(
            "build, pull request or ask evidence is unavailable; restore it and preview again",
        )
        .into());
    }
    let prefix = repo
        .prefix()
        .ok_or_else(|| usage("project has no ticket prefix"))?;
    let pending = pending_launches(&history.read_replay()?, prefix);
    if let Some(id) = pending.iter().find(|id| {
        inputs
            .builds
            .as_ref()
            .is_none_or(|builds| !builds.contains_key(*id))
    }) {
        return Err(usage(&format!(
            "wait for the pending launch of {id} to settle, then preview again"
        ))
        .into());
    }
    let current = serde_json::to_vec(&report).map_err(io::Error::other)?;
    if current != reviewed.trim_ascii() {
        return Err(usage(
            "preview is stale or belongs to another checkout; run column preview --json again",
        )
        .into());
    }
    let rows = resolved(&report, &inputs, &answers)?;
    let record = repo.switch_to_board(&rows, Timestamp::now(), Role::Owner)?;
    if args.json {
        output::json(&record).map_err(CliError::Stdout)
    } else {
        writeln!(
            io::stdout().lock(),
            "Project switched to the board. Commit {}.",
            record.display()
        )?;
        Ok(())
    }
}

fn resolved<'a>(
    report: &super::Report<'a>,
    inputs: &super::Inputs<'_>,
    answers: &BTreeMap<String, Column>,
) -> Result<Vec<CutoverRow<'a>>, CliError> {
    let uncertain: BTreeSet<_> = report.uncertain.iter().map(|row| row.id).collect();
    if answers.keys().map(String::as_str).collect::<BTreeSet<_>>() != uncertain {
        return Err(
            usage("provide one resolution for every uncertain case and no other cards").into(),
        );
    }
    let mut rows = Vec::new();
    for row in &report.tickets {
        let column = answers.get(row.id).copied().unwrap_or(row.column);
        let pull = row.pull.map(|(url, _)| url);
        if column != row.column
            && (inputs
                .builds
                .as_ref()
                .is_some_and(|builds| builds.contains_key(row.id))
                || (pull.is_some() && !matches!(column, Column::Review | Column::Blocked))
                || column == Column::Done
                || (column == Column::Blocked && row.target.is_none() && pull.is_none()))
        {
            return Err(usage(&format!("{}: resolution would lose a live run or pull, close the ticket, or block it without a target", row.id)).into());
        }
        rows.push(CutoverRow {
            id: row.id,
            column,
            reason: if column == row.column {
                row.reason
            } else {
                "Resolved by the owner at cutover"
            },
            target: row.target,
            pull: pull.filter(|url| {
                column == Column::Review || row.target == Some(*url) || column != row.column
            }),
            dependency: row.reason == "Ticket dependency",
        });
    }
    Ok(rows)
}
