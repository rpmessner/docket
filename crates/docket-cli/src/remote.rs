mod images;
use docket_core::{
    Repository, coordinator, herdr,
    question::Questions,
    remote::{self, Config, Kind, Overview, Project, Section, Sections, pulls},
    steps::Steps,
};
use docket_platform::expand_home;
use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub(super) const GROUP: &str = "remote";
pub(super) const ACT: &str = "act";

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
    if verb == "pair" {
        return pair(&mut io::stdin().lock(), &mut io::stdout().lock());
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
    let mut book =
        remote::Book::open(&docket_platform::data_dir()?.join(docket_core::store_paths::REMOTE))?;
    let mut scored = None;
    let bytes = match verb {
        ACT => {
            let request: remote::Request = serde_json::from_slice(&bytes)?;
            let receipt = book.act(&request)?;
            scored = Some(PathBuf::from(request.project));
            serde_json::to_vec(&receipt)?
        }
        "notify" => serde_json::to_vec(&book.notify(&serde_json::from_slice(&bytes)?)?)?,
        "retire" => serde_json::to_vec(&book.retire(&serde_json::from_slice(&bytes)?)?)?,
        "snapshot" if version.read.as_deref() == Some("allocation") => {
            let store = book.store.clone();
            drop(book);
            let limits = docket_core::capacity::Limits::read(&docket_platform::window_config()?)?;
            let config = coordinator::Config::read()?;
            let allocation = crate::slots::allocation(&config, &limits);
            serde_json::to_vec(&remote::AllocationSnapshot { store, allocation })?
        }
        "snapshot" if version.read.as_deref() == Some("home") => {
            let store = book.store.clone();
            drop(book);
            home(store, &bytes)?
        }
        "snapshot" if version.read.as_deref() == Some("triage") => {
            let _request: Request = serde_json::from_slice(&bytes)?;
            let store = book.store.clone();
            drop(book);
            let page = crate::ticket_state::remote_triage();
            serde_json::to_vec(&remote::TriageSnapshot { store, page })?
        }
        "snapshot" if version.read.as_deref() == Some("detail") => {
            #[derive(serde::Deserialize)]
            #[serde(untagged)]
            enum Detail {
                Document(remote::DocumentRequest),
                Image(remote::ImageRequest),
            }
            let store = book.store.clone();
            drop(book);
            match serde_json::from_slice(&bytes)? {
                Detail::Document(request) => document(store, &request)?,
                Detail::Image(request) => images::reply(store, &request)?,
            }
        }
        "snapshot" => {
            let input: Request = serde_json::from_slice(&bytes)?;
            if !matches!(input.read.as_str(), "overview" | "tickets") {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            let receipts = input
                .lookup
                .iter()
                .map(|id| book.lookup(id))
                .collect::<io::Result<Vec<_>>>()?;
            let store = book.store.clone();
            drop(book);
            serde_json::to_vec(&overview(store, receipts, input.read == "tickets"))?
        }
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    if bytes.len() >= 8_000_000 {
        return Err(io::Error::other("Overview exceeds the Herdr reply limit"));
    }
    let mut out = io::stdout().lock();
    out.write_all(&bytes)?;
    out.flush()?;
    // Reply first: a remote Go must not wait on Jev.
    if let Some(project) = scored {
        docket_core::jev::after_write(&project);
    }
    Ok(())
}

fn pair(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    use docket_core::pull::signed::exchange_wire as wire;
    use docket_platform::control;
    let mut bytes = Vec::new();
    input.take(16_385).read_to_end(&mut bytes)?;
    let request: wire::Request = wire::decode(&bytes)?;
    let reply = if request.v != wire::VERSION {
        wire::respond::<()>(&request, Err(wire::Refusal::Invalid))?
    } else if let Ok(stream) = control::connect_pairing() {
        control::write_pairing(&stream, &wire::encode(&request)?, wire::LIMIT)?;
        control::read_pairing(&stream, wire::LIMIT)?
    } else {
        wire::respond::<()>(&request, Err(wire::Refusal::Unavailable))?
    };
    output.write_all(&reply)?;
    output.flush()
}

fn home(store: String, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let request = serde_json::from_slice(bytes)?;
    Ok(serde_json::to_vec(
        &crate::ticket_state::remote_home::read(store, request)?,
    )?)
}

fn document(store: String, request: &remote::DocumentRequest) -> io::Result<Vec<u8>> {
    let config = coordinator::Config::read()?;
    let roots: Vec<_> = config.repos.into_iter().map(expand_home).collect();
    let repo = roots
        .iter()
        .find(|root| root.to_str() == Some(&request.project))
        .map(|root| Repository::load_with(root, Some(&roots)))
        .transpose()
        .map_err(|_error| io::Error::other("Cannot read the ticket checkout"))?;
    Ok(serde_json::to_vec(&request.reply(store, repo.as_ref()))?)
}

/// The peer's running window and installed CLI, and its updater's status.
fn revision() -> remote::PeerRevision {
    let (window_open, running) = match super::ui::running_sha() {
        Ok(super::ui::Window::Open(sha)) => (true, sha),
        _ => (false, None),
    };
    let updater = docket_platform::updater_dir()
        .map_or((remote::Updater::Unverified, None), |root| {
            remote::read_updater(&root)
        });
    remote::observe_peer(window_open, running, docket_wire::SOURCE_SHA, updater)
}

fn overview(store: String, receipts: Vec<remote::Receipt>, tickets: bool) -> Overview {
    let mut result = Overview {
        ticket_version: Some(1),
        home_version: Some(1),
        triage_version: Some(1),
        signed_approval_version: None,
        revision: Some(revision()),
        store,
        receipts,
        v: 1,
        as_of: remote::now(),
        config: Config::Ok,
        reason: None,
        projects: vec![],
        global: None,
        allocation_version: Some(1),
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
    let snapshot = herdr::snapshot();
    let builds = snapshot.as_ref().map(|s| &s.builds);
    let limits = docket_platform::window_config()
        .and_then(|path| docket_core::capacity::Limits::read(&path));
    let live = Builds {
        config: &config,
        snapshot: &snapshot,
        notifications: remote::notifications(),
        labels: builds.into_iter().next().map(Vec::as_slice),
        limits: limits.as_ref().into_iter().next(),
    };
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
                    scope.spawn(move || project(root, kind, roots, live, tickets))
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

struct Builds<'a> {
    config: &'a coordinator::Config,
    snapshot: &'a io::Result<herdr::Snapshot>,
    notifications: bool,
    labels: Option<&'a [String]>,
    limits: Option<&'a docket_core::capacity::Limits>,
}

impl Builds<'_> {
    fn ids(&self, repo: &Repository) -> Option<BTreeSet<String>> {
        self.snapshot
            .as_ref()
            .into_iter()
            .next()
            .map(|s| s.building_ids_for(repo))
    }

    fn terminals(
        &self,
        repo: &Repository,
    ) -> Option<std::collections::BTreeMap<String, herdr::Build>> {
        self.snapshot
            .as_ref()
            .into_iter()
            .next()
            .map(|s| s.terminals_for(repo))
    }
}

fn ledger(
    repo: &Repository,
    roots: &[PathBuf],
    live: &Builds<'_>,
    a: &remote::Approvals,
    rows: &mut [remote::Work],
    inputs: (
        &[docket_core::question::Question],
        &[docket_core::steps::OwnerStep],
        &[remote::Pull],
    ),
) {
    let (questions, steps, pulls) = inputs;
    let holds = repo.observed_holds(roots);
    let foreign_asks = docket_core::stalled::foreign_asks(repo);
    let evidence = docket_core::stalled::Evidence {
        questions,
        steps,
        holds: Some(&holds),
        capacity: a.capacity.clone(),
        terminals: live.terminals(repo),
        pulls: pulls
            .iter()
            .flat_map(|pull| {
                docket_core::forge::mentions(&pull.head)
                    .into_iter()
                    .map(move |id| (id, pull.number))
            })
            .collect(),
        pulls_unknown: false,
        foreign_asks: foreign_asks.into(),
    };
    remote::ledger(repo, &evidence, a.live.as_ref(), rows);
}

fn project_pulls(root: &Path, kind: Kind, checkout: Option<&Repository>) -> Section<remote::Pull> {
    let mut section = Section::new(pulls(root, kind));
    for pull in section.rows.iter_mut().flatten() {
        pull.details.issue_ticket = checkout.and_then(|repo| pull.ticket_hint(repo));
    }
    section
}
fn project(
    root: &Path,
    kind: Kind,
    roots: &[PathBuf],
    live: &Builds<'_>,
    include_tickets: bool,
) -> Project {
    let mut approvals = None;
    let mut checkout = None;
    let mut tickets = (include_tickets && kind == Kind::Repos)
        .then(|| Section::new(Err("Check the checkout and ticket files")));
    let (questions, steps, mut go) = if kind == Kind::Watch {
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
                    .map(|repo| {
                        let ids = live.ids(&repo);
                        let labels = ids.as_ref();
                        approvals = repo
                            .remote_approvals(labels, live.labels, live.limits)
                            .into_iter()
                            .next();
                        if include_tickets {
                            tickets = Some(remote::tickets(&repo, labels));
                        }
                        let rows = remote::work(&repo, roots, labels);
                        checkout = Some(repo);
                        rows
                    })
                    .map_err(|_error| "Check the checkout and ticket files"),
            ),
        )
    };
    let pulls = project_pulls(root, kind, checkout.as_ref());
    if let (Some(repo), Some(a), Some(q), Some(s), Some(p)) = (
        checkout,
        approvals.as_mut(),
        questions.rows.as_ref(),
        steps.rows.as_ref(),
        pulls.rows.as_ref(),
    ) {
        a.notifications = Some(live.notifications);
        a.pickup = remote::pickup(&repo, roots, a, q, s, p);
        if let Some(rows) = go.rows.as_mut() {
            ledger(&repo, roots, live, a, rows, (q, s, p));
        }
    }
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
    let outcomes = remote::outcomes(root, live.config, live.snapshot);
    let name = root.file_name().unwrap_or_default();
    Project {
        coordinator: None,
        key: root.to_string_lossy().into_owned(),
        name: name.to_string_lossy().into_owned(),
        kind,
        sections: Sections {
            approvals,
            tickets,
            questions,
            step_versions: Some(step_versions),
            steps,
            go,
            pulls,
            outcomes: Some(Section::new(outcomes)),
            outcome_notifications: Some(live.notifications),
        },
    }
}
