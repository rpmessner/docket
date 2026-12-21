use super::{FileList, Live, read_changes};
use crate::pulls::{Pull, forge::parse, tests::SAMPLE};
use docket_core::pull::records::ChangedFile;
use std::cell::Cell;

fn fixture() -> (Pull, impl Fn() -> Live) {
    let base = "b".repeat(40);
    let mut row = parse(SAMPLE.as_bytes()).unwrap().remove(0);
    row.base_ref_oid.clone_from(&base);
    let metadata = row.metadata.clone();
    let live = move || Live {
        url: metadata.url.clone(),
        state: "OPEN".into(),
        head_ref_oid: metadata.head_ref_oid.clone(),
        head_ref_name: metadata.head_ref_name.clone(),
        base_ref_name: metadata.base_ref_name.clone(),
        base_ref_oid: metadata.base_ref_oid.clone(),
        body: String::new(),
        changed_files: 1,
        status_check_rollup: Some(metadata.check_rollup()),
    };
    (row, live)
}

fn renamed_from_protected() -> Vec<ChangedFile> {
    vec![ChangedFile {
        filename: "src/new.rs".into(),
        previous_filename: Some(".factory/old.rs".into()),
    }]
}

#[test]
fn preserves_both_paths_of_a_rename_for_the_pinned_head() {
    let (row, metadata) = fixture();
    assert_eq!(
        read_changes(
            &row,
            || Some(metadata()),
            |_| Some(renamed_from_protected())
        ),
        Some(FileList::Complete(renamed_from_protected()))
    );
}

#[test]
fn no_file_read_for_a_head_other_than_the_displayed_head() {
    let (row, metadata) = fixture();
    let changed = || {
        Some(Live {
            head_ref_oid: "c".repeat(40),
            ..metadata()
        })
    };
    assert_eq!(
        read_changes(&row, changed, |_| panic!("unmatched head")),
        None
    );
}

#[test]
fn discards_paths_if_the_base_moves_during_pagination() {
    let (row, metadata) = fixture();
    let paged = Cell::new(false);
    let live = || {
        let mut live = metadata();
        if paged.get() {
            live.base_ref_oid = "d".repeat(40);
        }
        Some(live)
    };
    assert_eq!(
        read_changes(&row, live, |_| {
            paged.set(true);
            Some(renamed_from_protected())
        }),
        None
    );
    assert!(paged.get());
}
