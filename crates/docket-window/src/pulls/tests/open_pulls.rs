use super::{ATLAS_REMOTE, HEAD, SAMPLE, fixture_url};
use crate::pulls::{Cache, Feed, Instant, Pull, forge};
use docket_core::pull::rules::Rules;
use std::path::Path;

pub(crate) const BASE: &str = "work/atlas";
pub(crate) const FIRST: &str = "Keep saved routes after signing out";
pub(crate) const UNRECORDED: &str = "Fix typos in the trail guide";
pub(crate) const SECOND: &str = "Show the last map update";
pub(crate) const OTHER: &str = "Update the map data license";

pub(crate) fn seed(feed: &mut Feed, root: &Path, extra_waiting: u64) {
    let mut cache = Cache::new(Instant::now());
    cache.remote = docket_core::forge::Remote::parse(ATLAS_REMOTE);
    cache.rules = Rules::WorkBranch {
        branch: BASE.into(),
        default_branch: Some("main".into()),
        linked: false,
        records: None,
        release_branches: vec![],
    };
    let mut pulls = Vec::new();
    for (number, title, head, base) in [
        (81, FIRST, "fix/atlas-18-saved-routes", BASE),
        (82, UNRECORDED, "docs/trail-guide-typos", BASE),
        (83, SECOND, "feat/atlas-21-map-update", BASE),
        (84, OTHER, "chore/atlas-24-map-license", "main"),
    ] {
        pulls.push(row(SAMPLE, number, title, head, base));
    }
    for i in 0..extra_waiting {
        let number = 100_u64.saturating_add(i);
        pulls.push(row(
            SAMPLE,
            number,
            &format!("Map improvement {number}"),
            &format!("feat/atlas-{number}-map"),
            BASE,
        ));
    }
    for pull in pulls.iter().filter(|pull| pull.number != 82) {
        cache.recorded.insert_url(&pull.url);
    }
    cache.rows = Some(pulls);
    feed.listings.insert(root.to_owned(), cache);
}

pub(crate) fn seed_other_states(feed: &mut Feed, root: &Path) {
    use crate::pulls::approval::Saved;
    use docket_core::pull::sent_back::Delivery;

    let cache = feed.listings.get_mut(root).unwrap();
    let mut rows = [
        row(
            SAMPLE,
            85,
            "Handle offline trail searches",
            "feat/atlas-27-offline",
            BASE,
        ),
        row(
            &SAMPLE.replace("MERGEABLE", "CONFLICTING"),
            86,
            "Repair broken route links",
            "fix/atlas-28-links",
            BASE,
        ),
        row(
            SAMPLE,
            87,
            "Add a saved routes index",
            "feat/atlas-29-index",
            "fix/atlas-18-saved-routes",
        ),
        row(
            SAMPLE,
            88,
            "Publish the winter maps",
            "release/atlas-winter",
            "release",
        ),
    ];
    for pull in &mut rows {
        cache.recorded.insert_url(&pull.url);
        match pull.number {
            85 => {
                cache
                    .approvals
                    .insert(pull.url.clone(), Saved::Receipt(HEAD.into()));
            }
            86 => {
                let mut record = pull.request_fix();
                record.delivery = Delivery::Sent("atlas-coordinator".into());
                pull.sent_back = Some(record);
            }
            88 => pull.explanation.release_target = true,
            _ => {}
        }
    }
    cache.rows.as_mut().unwrap().extend(rows);
}

fn row(sample: &str, number: u64, title: &str, head: &str, base: &str) -> Pull {
    let remote = docket_core::forge::Remote::parse(ATLAS_REMOTE);
    let data = sample
        .replace("\"number\":7", &format!("\"number\":{number}"))
        .replace("Rebuild index", title)
        .replace("feat/test-1.1-index", head)
        .replace("\"main\"", &format!("\"{base}\""))
        .replace(
            &fixture_url("alpha", 7),
            &remote.repo().unwrap().pull(number),
        );
    forge::parse(data.as_bytes()).unwrap().pop().unwrap()
}
