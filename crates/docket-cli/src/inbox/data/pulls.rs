//! Only present a PR when a readable local listing and verdict allow the window's Approve action.
use docket_core::{
    Repository,
    design_review::{Designs, Review},
    forge::{self, Repo},
    owner_ops::{
        pull::{self, DesignEvidence, Event},
        pull_listing::{OpenPull, PullMetadata, parse_open_pulls},
    },
    pull::{
        receipt::{Store, Verdict},
        rules::Rules,
    },
};
use docket_platform::checkout;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

/// Everything shown for a pull, plus the exact inputs Approve is pinned to.
#[derive(Clone, Debug)]
pub(in crate::inbox) struct Details {
    pub(in crate::inbox) number: u64,
    pub(in crate::inbox) title: String,
    pub(in crate::inbox) url: String,
    pub(in crate::inbox) head: String,
    pub(in crate::inbox) references: Vec<String>,
    pub(in crate::inbox) metadata: PullMetadata,
    pub(in crate::inbox) body: String,
    pub(in crate::inbox) review: Review,
    pub(in crate::inbox) state: pull::State,
    pub(in crate::inbox) evidence: pull::DisplayedEvidence,
}
// Metadata is compared by the inputs a review pins, not by its listing noise.
impl PartialEq for Details {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
            && self.title == other.title
            && self.references == other.references
            && self.metadata.same_review_refs(&other.metadata)
            && self.body == other.body
            && self.review == other.review
            && self.state == other.state
            && self.evidence == other.evidence
    }
}
impl Eq for Details {}

fn candidate(
    row: OpenPull,
    repo: &Repo,
    root: &Path,
    rules: &Rules,
    designs: &Designs,
    configured: &[PathBuf],
) -> Result<Option<Details>, ()> {
    let p = &row.metadata;
    if !p.url.eq_ignore_ascii_case(&repo.pull(p.number)) {
        return Err(());
    }
    if pull::step(p.readiness().decision(), Event::Approve).is_err()
        || rules.is_release_target(&p.base_ref_name)
        || rules
            .work_branch()
            .is_some_and(|branch| branch != p.base_ref_name)
    {
        return Ok(None);
    }
    let store = Store::local(&p.url, root, false)
        .map_err(|_reason| ())?
        .with_rules(rules)
        .with_repos(configured.to_vec());
    match store.allows_pull(&p.head_ref_name, &p.base_ref_name) {
        Ok(()) => (),
        Err(Verdict::WrongTarget | Verdict::Unrecorded) => return Ok(None),
        Err(_) => return Err(()),
    }
    if !crate::pull::inbox_needs_approval(&store, p).map_err(|_reason| ())? {
        return Ok(None);
    }
    let review = match pull::design_evidence(p, &row.body, designs, repo) {
        DesignEvidence::Unmarked => Review::default(),
        DesignEvidence::Checked(review) | DesignEvidence::NeedsPictures(review) => review,
        DesignEvidence::Unreadable(_) | DesignEvidence::WrongOrigin(_) => return Err(()),
    };
    let links = pulldown_cmark::Parser::new_ext(&row.body, pulldown_cmark::Options::ENABLE_TABLES)
        .filter_map(|event| {
            if let pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { dest_url, .. }) = event
            {
                Some(dest_url.into_string())
            } else {
                None
            }
        });
    let references = forge::mentions(&p.head_ref_name)
        .into_iter()
        .chain(forge::mentions(&p.title))
        .chain(forge::mentions(&row.body))
        .chain(review.tickets.iter().cloned())
        .chain(links)
        .chain(review.images.iter().map(|image| image.url.clone()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let evidence = if review == Review::default() {
        pull::DisplayedEvidence::Unmarked
    } else {
        pull::DisplayedEvidence::Marked
    };
    let state = row.metadata.readiness().decision();
    let p = row.metadata;
    Ok(Some(Details {
        number: p.number,
        title: p.title.clone(),
        url: p.url.clone(),
        head: p.head_ref_oid.clone(),
        metadata: p,
        body: row.body,
        review,
        references,
        state,
        evidence,
    }))
}

pub(super) fn read(root: &Path, configured: &[PathBuf]) -> Result<(Vec<Details>, bool), ()> {
    read_with(root, configured, None)
}

/// `path` replaces the forge command's search path; tests use it for a fake forge.
pub(in crate::inbox) fn read_with(
    root: &Path,
    configured: &[PathBuf],
    path: Option<&std::ffi::OsStr>,
) -> Result<(Vec<Details>, bool), ()> {
    let remote = if let Some(link) = Repository::code_link(root) {
        link.root().map_err(|_error| ())?;
        link.remote
    } else {
        Repository::code_remote(root)
    };
    let Some(remote) = remote else {
        return Ok((Vec::new(), false));
    };
    let Some(repo) = remote.repo() else {
        return Ok((Vec::new(), false));
    };
    let bytes = forge::response(checkout::run(
        root,
        path,
        Duration::from_secs(12),
        forge::LIST_LIMIT,
        forge::open_pulls(repo),
    ))
    .map_err(|_error| ())?;
    let rows = parse_open_pulls(&bytes).map_err(|_error| ())?;
    if rows.is_empty() {
        return Ok((Vec::new(), false));
    }
    let mut incomplete = rows.len() >= forge::MAX_ROWS;
    let designs = Designs::load(root).map_err(|_error| ())?;
    let rules = Rules::resolve(root);
    let advisory = forge::advisory_checks(root);
    let mut items = Vec::new();
    for mut row in rows {
        row.metadata.classify(&advisory);
        match candidate(row, repo, root, &rules, &designs, configured) {
            Ok(Some(item)) => items.push(item),
            Ok(None) => (),
            Err(()) => incomplete = true,
        }
    }
    Ok((items, incomplete))
}
