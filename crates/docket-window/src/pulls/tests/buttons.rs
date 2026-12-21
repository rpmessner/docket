use crate::pulls::{
    Feed, Receipt, Trigger, approval::Saved, design::Evidence, forge, tests::SAMPLE,
};

use docket_core::{
    design_review::{Capture, Change, Gap},
    pull::sent_back::Delivery,
};

use std::sync::Arc;

fn pull(state: &str, index: usize, ticket: &str) -> crate::pulls::Pull {
    let mut data = SAMPLE
        .replace(
            "Rebuild index",
            "Restore the selected album when switching displays",
        )
        .replace("test-1.1-index", &format!("{ticket}-album"));
    if matches!(
        state,
        "failed" | "conflict" | "sending" | "telling" | "sent" | "retry" | "error"
    ) {
        data = if state == "failed" {
            data.replace("SUCCESS", "FAILURE")
        } else {
            data.replace("MERGEABLE", "CONFLICTING")
        };
    }
    if state == "pending" {
        data = data.replace("MERGEABLE", "UNKNOWN");
    }
    let mut p = forge::parse(data.as_bytes()).unwrap().pop().unwrap();
    // Give repeated snapshots separate receipt keys while keeping the same display number.
    p.url.push_str(&index.to_string());
    if state != "loading" {
        let r = Arc::make_mut(&mut p.review);
        r.tickets.push(ticket.into());
        r.changes.push(Change {
            key: "album".into(),
            description: Some("Remember selection".into()),
        });
        for side in ["Before", "After"] {
            r.images.push(Capture {
                key: "album".into(),
                side,
                url: format!("https://example.org/{side}.png"),
            });
        }
        p.evidence = Evidence::Checked;
    }
    p
}

pub(crate) fn carried(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    seed(feed, root, &["ready"], false, now);
    let cache = feed.listings.get_mut(root).unwrap();
    let row = cache.rows.as_mut().unwrap().first_mut().unwrap();
    let earlier = format!("7b4c1e2{:033}", 0);
    cache
        .approvals
        .insert(row.url.clone(), Saved::Receipt(earlier.clone()));
    row.carried_from = Some(earlier);
}

pub(crate) fn blocked(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    seed(feed, root, &["ready"], false, now);
    let row = feed
        .listings
        .get_mut(root)
        .unwrap()
        .rows
        .as_mut()
        .unwrap()
        .first_mut()
        .unwrap();
    row.explanation.open_blockers = Ok(vec!["harbor-21".into()]);
}

pub(crate) fn release(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    seed(feed, root, &["ready"], false, now);
    let row = feed
        .listings
        .get_mut(root)
        .unwrap()
        .rows
        .as_mut()
        .unwrap()
        .first_mut()
        .unwrap();
    row.base_ref_name = "release".into();
    row.explanation.release_target = true;
}

pub(crate) fn title() -> String {
    "A long pull title ".repeat(10).chars().take(160).collect()
}

pub(crate) fn first_key(feed: &Feed, root: &std::path::Path) -> (String, String) {
    let row = &feed.listings[root].rows.as_ref().unwrap()[0];
    (row.url.clone(), row.head_ref_oid.clone())
}

pub(crate) fn approvals(feed: &Feed, root: &std::path::Path) -> (usize, usize, bool) {
    let cache = &feed.listings[root];
    (
        cache.approvals.len(),
        feed.receipts.len(),
        feed.receipts.values().any(|r| matches!(r, Receipt::Saving)),
    )
}

pub(crate) fn seed(
    feed: &mut Feed,
    root: &std::path::Path,
    states: &[&str],
    long: bool,
    now: crate::pulls::Instant,
) {
    feed.receipts.clear();
    feed.sending.clear();
    feed.fix_errors.clear();
    seed_rows(
        feed,
        root,
        states.iter().map(|s| (None, *s)),
        long,
        now,
        "docket-dnc.37.17",
    );
}

pub(crate) fn album(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    use jiff::ToSpan;
    seed(feed, root, &["ready"], false, now);
    let day = docket_core::status::today()
        .parse::<jiff::civil::Date>()
        .unwrap()
        .checked_sub(3.days())
        .unwrap();
    let rows = feed.listings.get_mut(root).unwrap().rows.as_mut().unwrap();
    rows.first_mut().unwrap().created_at = format!("{day}T11:24:38Z");
}

pub(crate) fn numbered(
    feed: &mut Feed,
    root: &std::path::Path,
    rows: &[(u64, &str)],
    now: crate::pulls::Instant,
) {
    seed_rows(
        feed,
        root,
        rows.iter().map(|&(n, s)| (Some(n), s)),
        false,
        now,
        "docket-dnc.37.17",
    );
}

pub(crate) fn harbor_help_pair(feed: &mut Feed, root: &std::path::Path) {
    let cache = feed.listings.get_mut(root).unwrap();
    cache.approvals.clear();
    let mut first = pull("ready", 0, "harbor-37.17");
    first.number = 42;
    first.url = super::fixture_url("harbor", 42);
    first.title = "Restore the selected album when switching displays".into();
    first.head_ref_name = "feat/harbor-37.17-album".into();
    first.base_ref_name = "main".into();
    first.created_at = "2026-12-16T14:20:00Z".into();

    let mut second = pull("conflict", 1, "harbor-37.18");
    second.number = 41;
    second.url = super::fixture_url("harbor", 41);
    second.title = "Keep the import drawer open while indexing external drives".into();
    second.head_ref_name = "fix/harbor-37.18-drawer".into();
    second.base_ref_name = "main".into();
    second.created_at = "2026-12-15T09:10:00Z".into();

    cache.rows = Some(vec![first, second]);
    cache.error = None;
}

pub(crate) fn empty_read(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    feed.listings
        .get_mut(root)
        .unwrap()
        .finish(Ok(Vec::new()), now);
}

pub(crate) fn set_empty(feed: &mut Feed, root: &std::path::Path) {
    let cache = feed.listings.get_mut(root).unwrap();
    cache.rows = Some(Vec::new());
    cache.error = None;
}

pub(crate) fn set_loading(feed: &mut Feed, root: &std::path::Path) {
    let cache = feed.listings.get_mut(root).unwrap();
    cache.rows = None;
    cache.error = None;
}

pub(crate) fn linked(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    seed_rows(
        feed,
        root,
        [(Some(3), "checking")].into_iter(),
        false,
        now,
        "photo-kit.37.17",
    );
    let cache = feed.listings.get_mut(root).unwrap();
    let url = cache.remote.repo().unwrap().pull(3);
    let row = cache.rows.as_mut().unwrap().first_mut().unwrap();
    row.url = url.clone();
    cache.recorded.insert_url(&url);
}

pub(crate) fn linked_target_branch(
    feed: &mut Feed,
    root: &std::path::Path,
    now: crate::pulls::Instant,
) {
    use jiff::ToSpan;
    seed_rows(
        feed,
        root,
        [(Some(11), "ready"), (Some(12), "ready")].into_iter(),
        false,
        now,
        "photo-kit",
    );
    let today = docket_core::status::today()
        .parse::<jiff::civil::Date>()
        .unwrap();
    let four_days_ago = today.checked_sub(4.days()).unwrap();
    let one_day_ago = today.checked_sub(1.days()).unwrap();
    let cache = feed.listings.get_mut(root).unwrap();
    let remote = cache.remote.repo().unwrap().clone();
    let rows = cache.rows.as_mut().unwrap();
    let off = &mut rows[0];
    off.number = 11;
    off.url = remote.pull(11);
    off.title = "Release 2.4: publish darkroom presets".into();
    off.head_ref_name = "release/2.4-presets".into();
    off.base_ref_name = "main".into();
    off.created_at = format!("{four_days_ago}T09:15:00Z");
    Arc::get_mut(&mut off.sources).unwrap().ordered = Default::default();
    off.review = Arc::default();
    off.evidence = Evidence::Unmarked;
    let on = &mut rows[1];
    on.number = 12;
    on.url = remote.pull(12);
    on.title = "Restore the selected album when switching displays".into();
    on.head_ref_name = "feat/photo-kit-album".into();
    on.base_ref_name = "develop".into();
    on.created_at = format!("{one_day_ago}T14:20:00Z");
    on.review = Arc::default();
    on.evidence = Evidence::Unmarked;
    for url in [remote.pull(11), remote.pull(12)] {
        cache.recorded.insert_url(&url);
    }
}

pub(crate) fn fitted_other_target(
    feed: &mut Feed,
    root: &std::path::Path,
    now: crate::pulls::Instant,
) {
    linked_target_branch(feed, root, now);
    let rows = feed.listings.get_mut(root).unwrap().rows.as_mut().unwrap();
    rows.first_mut().unwrap().sources = pull("ready", 0, "photo-kit.37.17").sources;
}

/// Fixture for docket-f92: #9 unrecorded, #14 recorded on develop, #15 recorded stacked on #14.
pub(crate) fn linked_recorded(feed: &mut Feed, root: &std::path::Path, now: crate::pulls::Instant) {
    use jiff::ToSpan;
    seed_rows(
        feed,
        root,
        [(Some(9), "ready"), (Some(14), "ready"), (Some(15), "ready")].into_iter(),
        false,
        now,
        "photo-kit",
    );
    let today = docket_core::status::today()
        .parse::<jiff::civil::Date>()
        .unwrap();
    let ago = |days: i64| today.checked_sub(days.days()).unwrap();
    let cache = feed.listings.get_mut(root).unwrap();
    let remote = cache.remote.repo().unwrap().clone();
    cache.recorded = docket_core::pull::recorded::Recorded::default();
    let rows = cache.rows.as_mut().unwrap();

    let unrec = &mut rows[0];
    unrec.number = 9;
    unrec.url = remote.pull(9);
    unrec.title = "Update the image decoder to 3.2".into();
    unrec.head_ref_name = "deps/image-decoder-3.2".into();
    unrec.base_ref_name = "develop".into();
    unrec.created_at = format!("{}T09:15:00Z", ago(5));
    Arc::get_mut(&mut unrec.sources).unwrap().ordered = Default::default();
    unrec.review = Arc::default();
    unrec.evidence = Evidence::Unmarked;

    let parent = &mut rows[1];
    parent.number = 14;
    parent.url = remote.pull(14);
    parent.title = "Restore the selected album when switching displays".into();
    parent.head_ref_name = "feat/photo-kit-album".into();
    parent.base_ref_name = "develop".into();
    parent.created_at = format!("{}T14:20:00Z", ago(2));
    Arc::get_mut(&mut parent.sources).unwrap().ordered = Default::default();
    parent.review = Arc::default();
    parent.evidence = Evidence::Unmarked;

    let child = &mut rows[2];
    child.number = 15;
    child.url = remote.pull(15);
    child.title = "Export an album as a contact sheet".into();
    child.head_ref_name = "feat/photo-kit-export".into();
    child.base_ref_name = "feat/photo-kit-album".into();
    child.created_at = format!("{}T16:40:00Z", ago(1));
    Arc::get_mut(&mut child.sources).unwrap().ordered = Default::default();
    child.review = Arc::default();
    child.evidence = Evidence::Unmarked;

    for n in [14, 15] {
        cache.recorded.insert_url(&remote.pull(n));
    }
}

pub(crate) fn linked_branch_recorded(
    feed: &mut Feed,
    root: &std::path::Path,
    now: crate::pulls::Instant,
) {
    linked_recorded(feed, root, now);
    let cache = feed.listings.get_mut(root).unwrap();
    cache.recorded = docket_core::pull::recorded::Recorded::load(root).unwrap();
    let rows = cache.rows.as_mut().unwrap();
    rows[1].head_ref_name = "feat/photo-kit.37-album".into();
    rows[2].head_ref_name = "feat/photo-kit.38-export".into();
    rows[2].base_ref_name = "feat/photo-kit.37-album".into();
}

pub(crate) fn set_base_ref(feed: &mut Feed, root: &std::path::Path, index: usize, base: &str) {
    let cache = feed.listings.get_mut(root).unwrap();
    cache.rows.as_mut().unwrap()[index].base_ref_name = base.into();
}

pub(crate) fn record_receipt(feed: &mut Feed, root: &std::path::Path, index: usize) {
    let cache = feed.listings.get_mut(root).unwrap();
    let row = &cache.rows.as_ref().unwrap()[index];
    cache
        .approvals
        .insert(row.url.clone(), Saved::Receipt(row.head_ref_oid.clone()));
}

pub(crate) fn row_state(feed: &Feed, root: &std::path::Path, index: usize) -> (bool, bool) {
    let cache = &feed.listings[root];
    let row = &cache.rows.as_ref().unwrap()[index];
    (cache.approved(row), cache.waiting(row))
}

pub(crate) fn try_approve(
    shell: &mut crate::Shell,
    root: &std::path::Path,
    index: usize,
    cx: &mut gpui::Context<crate::Shell>,
) {
    let row = shell.pulls.listings[root].rows.as_ref().unwrap()[index].clone();
    shell.approve(root, &row, cx);
}

pub(crate) fn focused(feed: &Feed, w: &gpui::Window, cx: &gpui::App) -> bool {
    feed.order
        .focus
        .as_ref()
        .is_some_and(|f| f.contains_focused(w, cx))
}

pub(crate) fn received(feed: &Feed, number: u64) -> bool {
    feed.receipts
        .contains_key(&super::fixture_url("alpha", number))
}

fn seed_rows<'a>(
    feed: &mut Feed,
    root: &std::path::Path,
    states: impl Iterator<Item = (Option<u64>, &'a str)>,
    long: bool,
    now: crate::pulls::Instant,
    ticket: &str,
) {
    let cache = feed.listings.get_mut(root).unwrap();
    cache.approvals.clear();
    let mut rows = Vec::new();
    for (index, (number, state)) in states.enumerate() {
        let mut p = pull(state, index, ticket);
        if let Some(n) = number {
            p.number = n;
            p.url = super::fixture_url(&crate::model::name(root), n);
            p.created_at = format!("2026-12-13T11:{n:02}:00Z");
            p.title = match n {
                1 => "Keep the toolbar visible",
                2 => "Show the source library",
                3 => "Remember the last folder",
                4 => "Print contact sheets",
                5 => "Back up original photos",
                _ => "Import from a camera",
            }
            .into();
        }
        if long {
            p.title = title();
        }
        match state {
            "checking" => p.evidence = Evidence::Checking,
            "loading" => {
                p.screenshots = 2;
                feed.description.loading_fixture(root, &p);
            }
            "missing" => {
                let r = Arc::make_mut(&mut p.review);
                r.images.pop();
                r.gaps.push(Gap {
                    subject: "album".into(),
                    item: "After",
                    reason: "Missing".into(),
                });
            }
            "download" | "trying" => {
                p.evidence =
                    Evidence::download_fixture(p.review.images.last().unwrap(), state == "trying");
            }
            "outside" => {
                p.evidence = Evidence::outside_fixture(p.review.images.last().unwrap());
            }
            "unavailable" => p.evidence = Evidence::Failed("GitHub is unavailable".into()),
            "saving" => {
                feed.receipts.insert(p.url.clone(), Receipt::Saving);
            }
            "approved" | "quiet" => {
                cache
                    .approvals
                    .insert(p.url.clone(), Saved::Receipt(p.head_ref_oid.clone()));
                if state == "approved" {
                    feed.receipts
                        .insert(p.url.clone(), Receipt::Sent("t42".into()));
                }
            }
            "unsaved" => {
                feed.receipts
                    .insert(p.url.clone(), Receipt::Unsaved("Disk full".into()));
            }
            "sending" | "telling" => {
                feed.sending.insert(
                    p.key(),
                    if state == "sending" {
                        Receipt::Saving
                    } else {
                        Receipt::Telling("t42".into())
                    },
                );
            }
            "sent" | "retry" => {
                let mut record = p.request_fix();
                record.delivery = if state == "sent" {
                    Delivery::Sent("t42".into())
                } else {
                    Delivery::Failed("t42".into())
                };
                p.sent_back = Some(record);
            }
            "error" => {
                feed.fix_errors
                    .insert(p.key(), "Could not save request. Try again.".into());
            }
            "draft" => p.is_draft = true,
            _ => {}
        }
        rows.push(p);
    }
    cache.rows = (!rows.is_empty()).then_some(rows);
    if cache.rows.is_none() {
        cache.request(Trigger::Manual, now);
    }
}
