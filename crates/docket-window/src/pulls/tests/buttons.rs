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

pub(crate) fn title() -> String {
    "A long pull title ".repeat(10).chars().take(160).collect()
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
    let row = cache.rows.as_mut().unwrap().first_mut().unwrap();
    row.url = cache.remote.repo().unwrap().pull(3);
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
                feed.description.loading_fixture(&p);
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

pub(crate) fn visual_system_fixture(
    feed: &mut Feed,
    harbor: &std::path::Path,
    beacon: &std::path::Path,
    now: crate::pulls::Instant,
) {
    let make = |repo: &str,
                number: u64,
                title: &str,
                branch: &str,
                ticket: &str,
                mergeable: &str,
                screenshots: usize,
                sent_back: bool| {
        let data = SAMPLE
            .replace("\"number\":7", &format!("\"number\":{number}"))
            .replace("Rebuild index", title)
            .replace("feat/test-1.1-index", branch)
            .replace(
                "https://github.com/demo/alpha/pull/7",
                &format!("https://github.com/demo/{repo}/pull/{number}"),
            )
            .replace("MERGEABLE", mergeable);
        let mut p = forge::parse(data.as_bytes()).unwrap().pop().unwrap();
        p.screenshots = screenshots;
        if screenshots > 0 {
            let r = Arc::make_mut(&mut p.review);
            r.tickets.push(ticket.into());
            r.changes.push(Change {
                key: "delta".into(),
                description: Some("Sync status strip".into()),
            });
            for i in 0..(screenshots / 2) {
                for side in ["Before", "After"] {
                    r.images.push(Capture {
                        key: format!("change-{i}"),
                        side,
                        url: format!("https://example.org/{side}-{i}.png"),
                    });
                }
            }
            p.evidence = Evidence::Checked;
        }
        if sent_back {
            let mut record = p.request_fix();
            record.delivery = Delivery::Sent("t2j6".into());
            p.sent_back = Some(record);
        }
        p
    };

    let mut h_cache = crate::pulls::refresh::Cache::new(now);
    h_cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/harbor.git");
    assert!(h_cache.request(Trigger::Startup, now));
    let p42 = make(
        "harbor",
        42,
        "Stream delta snapshots over TLS",
        "feat/harb-1.2-delta",
        "harb-1.2",
        "MERGEABLE",
        4,
        false,
    );
    let p41 = make(
        "harbor",
        41,
        "Verify resume tokens after sleep",
        "feat/harb-1.3-resume",
        "harb-1.3",
        "MERGEABLE",
        0,
        false,
    );
    let p40 = make(
        "harbor",
        40,
        "Compact stale mirror segments",
        "fix/harb-1.4-compact",
        "harb-1.4",
        "CONFLICTING",
        0,
        true,
    );
    let p41_url = p41.url.clone();
    let p41_head = p41.head_ref_oid.clone();
    assert!(!h_cache.finish(Ok(vec![p42, p41, p40]), now));
    h_cache
        .approvals
        .insert(p41_url.clone(), Saved::Receipt(p41_head));
    feed.receipts.insert(p41_url, Receipt::Sent("t2j6".into()));
    feed.listings.insert(harbor.to_owned(), h_cache);

    let mut b_cache = crate::pulls::refresh::Cache::new(now);
    b_cache.remote = docket_core::forge::Remote::parse("git@github.com:demo/beacon.git");
    assert!(b_cache.request(Trigger::Startup, now));
    let p18 = make(
        "beacon",
        18,
        "Group quiet-hour notifications",
        "feat/beac-1.1-digest",
        "beac-1.1",
        "MERGEABLE",
        0,
        false,
    );
    assert!(!b_cache.finish(Ok(vec![p18]), now));
    feed.listings.insert(beacon.to_owned(), b_cache);
}
