use super::{Review, change_rows};
use docket_core::design_review::{Capture, Change, Gap};

fn review(changes: &[&str], images: &[(&str, &'static str, &str)]) -> Review {
    let mut review = Review::default();
    review.changes = changes
        .iter()
        .map(|&key| Change {
            key: key.into(),
            description: Some(format!("Describe {key}")),
        })
        .collect();
    review.images = images
        .iter()
        .map(|&(key, side, url)| Capture {
            key: key.into(),
            side,
            url: url.into(),
        })
        .collect();
    review
}

#[test]
fn all_new_changes_each_have_one_openable_picture() {
    let review = review(
        &["queue", "detail"],
        &[
            ("queue", "After", "new-queue.png"),
            ("detail", "After", "new-detail.png"),
        ],
    );
    let rows: Vec<_> = change_rows(&review).collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "Describe queue");
    assert_eq!(rows[0].urls().collect::<Vec<_>>(), ["new-queue.png"]);
    assert_eq!(rows[1].name, "Describe detail");
    assert_eq!(rows[1].urls().collect::<Vec<_>>(), ["new-detail.png"]);
}

#[test]
fn a_new_row_between_paired_rows_does_not_shift_either_pair() {
    let mut review = review(
        &["queue", "detail", "filter"],
        &[
            ("queue", "Before", "old-queue.png"),
            ("queue", "After", "updated-queue.png"),
            ("detail", "After", "new-detail.png"),
            ("filter", "Before", "old-filter.png"),
            ("filter", "After", "updated-filter.png"),
            ("filter", "Before", "old-filter-wide.png"),
            ("filter", "After", "updated-filter-wide.png"),
        ],
    );
    let rows: Vec<_> = change_rows(&review).collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows[0].urls().collect::<Vec<_>>(),
        ["old-queue.png", "updated-queue.png"]
    );
    assert_eq!(rows[1].urls().collect::<Vec<_>>(), ["new-detail.png"]);
    assert_eq!(
        rows[2].urls().collect::<Vec<_>>(),
        ["old-filter.png", "updated-filter.png"]
    );
    assert_eq!(
        rows[3].urls().collect::<Vec<_>>(),
        ["old-filter-wide.png", "updated-filter-wide.png"]
    );
    review.gaps.push(Gap::default());
    assert_eq!(change_rows(&review).count(), 0);
}
