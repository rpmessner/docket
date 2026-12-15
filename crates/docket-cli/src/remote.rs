mod images;
use docket_core::{
    Repository, coordinator, forge, herdr,
    pull::receipt::{Store, Verdict},
    question::Questions,
    remote::{self, Config, Kind, Overview, Project, Pull, Section, Sections},
    steps::Steps,
};
use docket_platform::{checkout, expand_home};
use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) fn run(verb: &str) -> io::Result<()> {
    #[derive(serde::Deserialize)]
    struct Version {
        v: u32,
        read: Option<String>,
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        #[serde(rename = "v")]
        _version: u32,
        read: String,
        #[serde(default)]
        lookup: Vec<String>,
    }
    let mut bytes = Vec::new();
    io::stdin().lock().take(1_048_577).read_to_end(&mut bytes)?;
    if bytes.len() > 1_048_576 {
        return Err(io::Error::other("Request too large"));
    }
    let version = serde_json::from_slice::<Version>(&bytes)?;
    if version.v != 1 {
        return io::stdout()
            .lock()
            .write_all(br#"{"error":"unsupported","supported":[1]}"#);
    }
    let mut book = remote::Book::open(&docket_platform::data_dir()?.join("remote"))?;
    let bytes = match verb {
        "act" => serde_json::to_vec(&book.act(&serde_json::from_slice(&bytes)?)?)?,
        "retire" => serde_json::to_vec(&book.retire(&serde_json::from_slice(&bytes)?)?)?,
        "snapshot" if version.read.as_deref() == Some("detail") => {
            let store = book.store.clone();
            drop(book);
            images::reply(store, &serde_json::from_slice(&bytes)?)?
        }
        "snapshot" => {
            let input: Request = serde_json::from_slice(&bytes)?;
            if input.read != "overview" {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let receipts = input
                .lookup
                .iter()
                .map(|id| book.lookup(id))
                .collect::<io::Result<Vec<_>>>()?;
            let store = book.store.clone();
            drop(book);
            serde_json::to_vec(&overview(store, receipts))?
        }
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    if bytes.len() >= 8_000_000 {
        return Err(io::Error::other("Overview exceeds the Herdr reply limit"));
    }
    io::stdout().lock().write_all(&bytes)
}

fn overview(store: String, receipts: Vec<remote::Receipt>) -> Overview {
    let mut result = Overview {
        store,
        receipts,
        v: 1,
        as_of: remote::now(),
        config: Config::Ok,
        reason: None,
        projects: vec![],
        global: None,
        next: (),
    };
    let config = docket_platform::window_config().and_then(|path| {
        if path.try_exists()? {
            coordinator::Config::read().map(Some)
        } else {
            Ok(None)
        }
    });
    let config = match config {
        Ok(Some(c)) => c,
        Ok(None) => {
            result.config = Config::Missing;
            return result;
        }
        Err(_) => {
            result.config = Config::Error;
            result.reason = Some(
                "Cannot read docket/config.toml. Check its permissions and TOML syntax.".into(),
            );
            return result;
        }
    };
    let watch = config.watched_roots();
    let roots: Vec<_> = config.repos.iter().cloned().map(expand_home).collect();
    let live = herdr::live_tickets();
    let mut seen = BTreeSet::new();
    let projects: Vec<_> = roots
        .iter()
        .chain(&watch)
        .filter(|root| seen.insert(*root))
        .collect();
    // GitHub latency dominates this read. Bound parallelism and preserve config order.
    for chunk in projects.chunks(4) {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = chunk
                .iter()
                .map(|root| {
                    let kind = if roots.contains(root) {
                        Kind::Repos
                    } else {
                        Kind::Watch
                    };
                    let roots = &roots;
                    let live = &live;
                    scope.spawn(move || project(root, kind, roots, live))
                })
                .collect();
            for job in jobs {
                match job.join() {
                    Ok(p) => result.projects.push(p),
                    Err(error) => std::panic::resume_unwind(error),
                }
            }
        });
    }
    // Observe last: a Focus check must not sit behind a slow GitHub read.
    let snapshot = herdr::coordinator_snapshot();
    result.global = remote::Coordinator::observe(&config, &snapshot, "");
    for p in &mut result.projects {
        if p.kind == Kind::Repos {
            p.coordinator = remote::Coordinator::observe(&config, &snapshot, &p.key);
        }
    }
    result
}

fn project(
    root: &Path,
    kind: Kind,
    roots: &[PathBuf],
    live: &io::Result<BTreeSet<String>>,
) -> Project {
    let (questions, steps, go) = if kind == Kind::Watch {
        (
            Section::new(Ok(vec![])),
            Section::new(Ok(vec![])),
            Section::new(Ok(vec![])),
        )
    } else {
        (
            Section::new(
                Questions::open(root)
                    .and_then(|s| s.list())
                    .map_err(|_error| "Check the ticket and question records"),
            ),
            Section::new(
                Steps::open(root)
                    .and_then(|s| s.list())
                    .map_err(|_error| "Check the owner step records"),
            ),
            Section::new(
                Repository::load_with(root, Some(roots))
                    .map(|repo| match live {
                        Ok(labels) => remote::work(&repo, roots, Some(labels)),
                        Err(_) => remote::work(&repo, roots, None),
                    })
                    .map_err(|_error| "Check the checkout and ticket files"),
            ),
        )
    };
    let pulls = Section::new(pulls(root, kind));
    let questions = Section::new(
        questions
            .rows
            .ok_or("Check the ticket and question records")
            .and_then(|rows| {
                rows.into_iter()
                    .map(remote::Card::new)
                    .collect::<io::Result<Vec<_>>>()
                    .map_err(|_error| "Cannot read question versions")
            }),
    );
    let (steps, step_versions) = match steps
        .rows
        .iter()
        .flatten()
        .map(|step| remote::step_version(step).map(|version| (step.id.clone(), version)))
        .collect::<io::Result<_>>()
    {
        Ok(versions) => (steps, versions),
        Err(_) => (
            Section::new(Err("Cannot read step versions")),
            std::collections::BTreeMap::new(),
        ),
    };
    Project {
        coordinator: None,
        key: root.to_string_lossy().into_owned(),
        name: root
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        kind,
        sections: Sections {
            questions,
            step_versions: Some(step_versions),
            steps,
            go,
            pulls,
        },
    }
}

fn pulls(root: &Path, kind: Kind) -> Result<Vec<Pull>, &'static str> {
    let url = checkout::remote_url(root).ok_or("No GitHub remote")?;
    let remote = forge::Remote::parse(&url);
    let repo = remote.repo().ok_or("Not a GitHub checkout")?;
    let bytes = forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(8),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    ))?;
    let mut rows: Vec<Pull> =
        serde_json::from_slice(&bytes).map_err(|_error| "Invalid GitHub reply")?;
    if rows.len() >= forge::MAX_ROWS {
        return Err("Too many open pull requests");
    }
    for p in &mut rows {
        if !repo.pull(p.number).eq_ignore_ascii_case(&p.url) {
            return Err("Unexpected GitHub pull URL");
        }
        p.details.image_version = Some(p.image_version().map_err(|_error| "Cannot version pull")?);
        p.details.approval_version = Some(1);
        let verdict = Store::local(&p.url, root, kind == Kind::Watch)
            .map_or_else(|reason| reason, |store| store.check(&p.oid));
        p.approved = match verdict {
            Verdict::OwnerApproved => Some(true),
            Verdict::Missing | Verdict::Stale => Some(false),
            Verdict::Malformed
            | Verdict::UnsupportedVersion
            | Verdict::WrongPull
            | Verdict::NotOwner
            | Verdict::NotWindow
            | Verdict::Ambiguous
            | Verdict::Unavailable
            | Verdict::Closed
            | Verdict::Unconfigured => None,
        };
    }
    Ok(rows)
}
