use super::{Build, CliError, Config, Project, Readers, Records, Slots, Timestamp, blocked};
use docket_core::{remote::TriagePage, ticket_state::blocked::TicketRef, triage::Page};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub(crate) fn remote_triage() -> Option<TriagePage> {
    if !docket_platform::window_config()
        .and_then(|path| path.try_exists())
        .is_ok_and(|exists| exists)
    {
        return None;
    }
    let Ok(config) = Config::read() else {
        return None;
    };
    let mut roots = super::roots(&config);
    let mut seen = BTreeSet::new();
    roots.retain(|root| !config.is_parked(root) && seen.insert(root.clone()));
    let pins = pinned_projects().unwrap_or_default();
    roots.sort_by_cached_key(|root| (!pins.contains(root), project_name(root).to_lowercase()));
    let mut page = None;
    let result = Readers {
        triage: true,
        ..Readers::default()
    }
    .report(&config, &roots, false, |report, _| {
        page.clone_from(&report.triage);
        Ok(())
    });
    result.is_ok().then_some(page).flatten()
}

fn pinned_projects() -> Option<BTreeSet<PathBuf>> {
    let Ok(file) =
        docket_platform::journal_dir().and_then(|dir| File::open(dir.join("pinned-projects.json")))
    else {
        return None;
    };
    let Ok(pins) = serde_json::from_reader(file.take(1024 * 1024)) else {
        return None;
    };
    Some(pins)
}

fn project_name(root: &Path) -> String {
    root.file_name()
        .unwrap_or(root.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub(super) fn page<'a>(
    projects: &[Project<'a>],
    records: &'a [Result<Records, CliError>],
    slots: &'a Slots<'a>,
    live: &'a BTreeMap<String, Build>,
    now: Timestamp,
) -> TriagePage {
    let lookup = blocked::Lookup::read(records);
    let mut unreadable = Vec::new();
    let mut repos = Vec::new();
    let mut evidence = BTreeMap::new();
    for (project, record) in projects.iter().zip(records) {
        if let Ok(record) = record {
            repos.push(&record.repo);
            evidence.insert(
                &record.repo.root,
                (
                    record,
                    project
                        .tickets
                        .iter()
                        .map(|row| (row.id, row))
                        .collect::<BTreeMap<_, _>>(),
                ),
            );
        } else {
            unreadable.push(project_name(project.root));
        }
    }
    let page = Page::read(&repos, None, now, |repo, ticket| {
        let Some((record, row)) = evidence
            .get(&repo.root)
            .and_then(|(record, rows)| Some((record, rows.get(ticket.id.as_str())?)))
        else {
            return (
                super::state::decide(&super::Facts::default(), now),
                None,
                Vec::new(),
            );
        };
        let key = TicketRef {
            project: Some(&repo.root),
            id: &ticket.id,
        };
        (
            row.answer,
            record.recorded_wait(ticket),
            lookup.targets(record, ticket, row, slots, live, key),
        )
    });
    let day = now.to_zoned(jiff::tz::TimeZone::system()).date();
    TriagePage::read(&page, day, unreadable, |key| lookup.asks.get(&key).copied())
}
