use super::{SAMPLE, fixture_url, parse, seed_repo_pull};
use crate::pulls::{Feed, Instant, Pull};
use docket_core::pull::receipt::{
    Allowed, ChangeCheck, MergeEvaluation, ProjectType, Refused, Requirement, TypedPolicy, Verdict,
};
use std::path::Path;

fn pull(project: &str, number: u64, title: &str, slug: &str) -> Pull {
    let json = SAMPLE
        .replace("alpha", project)
        .replace("Rebuild index", title)
        .replace("feat/test-1.1-index", &format!("feat/test-1.1-{slug}"))
        .replace("\"number\":7", &format!("\"number\":{number}"))
        .replace(&fixture_url(project, 7), &fixture_url(project, number))
        .replace("13T11", &format!("{}T11", number.saturating_add(6)));
    parse(json.as_bytes()).unwrap().remove(0)
}

fn explained(
    mut row: Pull,
    project_type: ProjectType,
    typed: TypedPolicy,
    verdict: Result<Allowed, Refused>,
) -> Pull {
    row.merge_info = Some(
        MergeEvaluation {
            pull: &row.url,
            head: &row.head_ref_oid,
            project_type,
            typed,
            verdict,
        }
        .into(),
    );
    row
}

fn seed(feed: &mut Feed, dir: &Path, now: Instant, project: &str, rows: Vec<Pull>) {
    let root = dir.join(project);
    seed_repo_pull(feed, &root, project, now, true);
    feed.listings.get_mut(&root).unwrap().rows = Some(rows);
}

pub(crate) fn seed_personal(feed: &mut Feed, dir: &Path, now: Instant) {
    use Requirement::{Satisfied, Unmet};
    let rows = [
        (
            7,
            "Keep pinned albums after a restart",
            "pinned-albums",
            Unmet,
            Unmet,
            Err(Verdict::Missing.into()),
        ),
        (
            8,
            "Restore the last library view",
            "library-view",
            Satisfied,
            Unmet,
            Err(Verdict::Missing.into()),
        ),
        (
            9,
            "Show the last successful sync",
            "sync-status",
            Satisfied,
            Satisfied,
            Ok(Allowed::Personal),
        ),
    ]
    .into_iter()
    .map(|(number, title, slug, gate, review, verdict)| {
        explained(
            pull("alpha", number, title, slug),
            ProjectType::Personal,
            TypedPolicy::Evaluated {
                gate,
                review: Some(review),
                changes: ChangeCheck::Clear,
            },
            verdict,
        )
    })
    .collect();
    seed(feed, dir, now, "alpha", rows);
}

pub(crate) fn seed_mixed(feed: &mut Feed, dir: &Path, now: Instant) {
    seed(
        feed,
        dir,
        now,
        "alpha",
        vec![explained(
            pull("alpha", 7, "Show account sync status", "sync-status"),
            ProjectType::Production,
            TypedPolicy::NotApplicable,
            Err(Verdict::Missing.into()),
        )],
    );
    let rows = [
        (
            7,
            "Try a compact photo grid",
            "compact-grid",
            ChangeCheck::Clear,
        ),
        (
            8,
            "Update the release workflow",
            "release-workflow",
            ChangeCheck::ProtectedPath,
        ),
    ]
    .into_iter()
    .map(|(number, title, slug, changes)| {
        explained(
            pull("beta", number, title, slug),
            ProjectType::Prototyping,
            TypedPolicy::Evaluated {
                gate: Requirement::Unmet,
                review: None,
                changes,
            },
            Err(Verdict::Missing.into()),
        )
    })
    .collect();
    seed(feed, dir, now, "beta", rows);
}

pub(crate) fn seed_records_fallback(feed: &mut Feed, dir: &Path, now: Instant) {
    seed(
        feed,
        dir,
        now,
        "alpha",
        vec![explained(
            pull("alpha", 7, "Record the sync follow-up", "sync-follow-up"),
            ProjectType::Personal,
            TypedPolicy::Evaluated {
                gate: Requirement::Unmet,
                review: Some(Requirement::Unmet),
                changes: ChangeCheck::Clear,
            },
            Ok(Allowed::Records),
        )],
    );
}

pub(crate) fn move_head(feed: &mut Feed, root: &Path) {
    let rows = feed.listings.get_mut(root).unwrap().rows.as_mut().unwrap();
    rows[0].head_ref_oid = "b".repeat(40);
}
