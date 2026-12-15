use super::{Entry, entries, loaded};

#[test]
fn groups_only_the_table_and_keeps_the_caption() {
    let body = "![outside](cover)\n\n| Before | After |\n| --- | --- |\n| ![](a) | ![](b) |\n| Old | Resting |";
    assert_eq!(
        entries(body),
        [
            Entry::Single("cover".into()),
            Entry::Pair {
                before: Some("a".into()),
                after: "b".into(),
                caption: "Old · Resting".into(),
            }
        ]
    );
}

#[test]
fn pull_layouts_keep_inline_and_following_captions() {
    // Real table layouts with fictional URLs and captions.
    for (body, expected) in [
        (
            include_str!("of9.txt"),
            &[
                Some("Alert card: unchanged"),
                Some("Chart included fog · Chart excludes fog"),
                Some(""),
                Some(""),
            ][..],
        ),
        (
            include_str!("oa6.txt"),
            &[
                Some("Stations (658 wide)"),
                None,
                Some("Split forecast (1198 wide) · Resting"),
                None,
            ][..],
        ),
        (
            include_str!("1ob.txt"),
            &[Some("marker on the highest peak"), Some(""), None][..],
        ),
    ] {
        let rows = entries(body);
        assert_eq!(rows.len(), expected.len());
        for (entry, prefix) in rows.iter().zip(expected) {
            let Entry::Pair {
                before,
                after,
                caption,
            } = entry
            else {
                panic!("unexpected single: {entry:?}")
            };
            assert_eq!(before.is_some(), prefix.is_some());
            assert!(after.starts_with("https://github.com/"));
            assert!(caption.starts_with(prefix.unwrap_or_default()));
        }
    }
    assert!(
        matches!(entries(include_str!("oa6.txt")).get(1), Some(Entry::Pair {caption,..}) if caption.starts_with("Opened: every station"))
    );
    assert!(
        matches!(entries(include_str!("1ob.txt")).last(), Some(Entry::Pair {caption,..}) if caption.starts_with("chart states"))
    );
}

#[test]
fn ambiguous_rows_stay_single_and_raw_html_never_adds_a_fetch() {
    for body in [
        "Before | After | More\n---|---|---\n![](a) | ![](b) | notes",
        "After | Before\n---|---\n![](a) | ![](b)",
        "Before | After\n![](a) | ![](b)",
        "Before | After\n---|---\n![](a) | ![](b) | extra",
        "Before | After\n---|---\n![](a) ![](b) |",
        "Before | After\n---|---\n![](a) <img src='other'> | ![](b)",
        "![](a)\n\n<img src='raw'>\n\n![](b)",
    ] {
        assert_eq!(
            entries(body),
            [Entry::Single("a".into()), Entry::Single("b".into())],
            "{body}"
        );
    }
}

#[test]
fn a_missing_half_cannot_borrow_the_next_change() {
    let body = "Before | After\n---|---\n![](a) | ![](b)\n![](c) | ![](d)\nnew | ![](e)";
    let changes = loaded(&["a", "c", "d", "e"].map(str::to_owned), entries(body));
    assert_eq!(
        changes
            .iter()
            .map(|c| (c.first, c.after))
            .collect::<Vec<_>>(),
        [(0, None), (1, Some(2)), (3, Some(3))]
    );
    assert!(loaded(&["a".into(), "d".into()], entries(body)).is_empty());
}
