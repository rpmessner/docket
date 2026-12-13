#[cfg(test)]
mod tests {
    use std::io::Write;

    use docket_core::{Repository, natural_cmp, parse, print, valid_id};
    use proptest::prelude::*;

    const FIXTURE: &str = include_str!("fixtures/canonical.ticket");

    #[test]
    fn canonical_file_is_byte_identical() {
        assert_eq!(
            print(&parse(FIXTURE).expect("parse")).expect("print"),
            FIXTURE
        );
    }

    proptest! {
        #[test]
        fn parse_write_parse_is_stable(title in "[^\\p{C}]{1,100}", labels in proptest::collection::vec("[a-zA-Z0-9_ :\\-]{1,20}", 0..10), body in ".{0,200}") {
            let mut ticket = parse(FIXTURE).expect("fixture");
            ticket.title = format!("Title: {title}");
            ticket.labels = labels.into_iter().map(|label| format!("label:{label}")).collect();
            ticket.labels.sort();
            ticket.body = format!("Body {body}\n");
            let encoded = print(&ticket).expect("encode");
            let decoded = parse(&encoded).expect("decode");
            prop_assert_eq!(&decoded, &ticket);
            prop_assert_eq!(print(&decoded).expect("re-encode"), encoded);
        }

        #[test]
        fn natural_order_is_antisymmetric(a in "[a-z0-9.]{1,50}", b in "[a-z0-9.]{1,50}") {
            prop_assert_eq!(natural_cmp(&a, &b), natural_cmp(&b, &a).reverse());
        }
    }

    #[test]
    fn ids_accept_legacy_codes_but_not_invalid_children() {
        for id in ["wow-194", "a_b-1", "fm-a.1.23", "dot-abcd"] {
            assert!(valid_id(id), "{id}");
        }
        for id in [
            "A-1", "a-", "a-1.0", "a-1.01", "a-1.", "a-1-2", "a-1.١", "../a-1",
        ] {
            assert!(!valid_id(id), "{id}");
        }
    }

    #[test]
    fn prefix_is_inferred_without_configuration() {
        let root = std::env::temp_dir().join(format!("docket-prefix-{}", std::process::id()));
        std::fs::create_dir_all(root.join("tickets")).expect("fixture directory");
        std::fs::File::create(root.join("tickets/test-1.md"))
            .expect("fixture")
            .write_all(FIXTURE.as_bytes())
            .expect("write fixture");
        let repository = Repository::load(&root).expect("fixture tickets");
        std::fs::remove_dir_all(&root).expect("cleanup");
        assert_eq!(repository.prefix(), Some("test"));
    }

    #[test]
    fn corpus_round_trips_when_explicitly_requested() {
        let Some(paths) = std::env::var_os("DOCKET_CORPUS_REPOS") else {
            return;
        };
        let manifest = std::env::var_os("DOCKET_CANONICAL_FILES")
            .expect("use tests/corpus.py for the independent oracle");
        let expected = std::fs::read_to_string(manifest).expect("canonical manifest");
        let expected: std::collections::BTreeSet<_> = expected.lines().collect();
        let mut canonical = 0_usize;
        let mut noncanonical = 0_usize;
        for path in std::env::split_paths(&paths) {
            for entry in std::fs::read_dir(path.join("tickets")).expect("tickets") {
                let path = entry.expect("entry").path();
                if path.extension().is_none_or(|ext| ext != "md") {
                    continue;
                }
                let original = std::fs::read_to_string(&path).expect("read");
                let ticket = parse(&original).expect("parse");
                let encoded = print(&ticket).expect("print");
                assert_eq!(
                    parse(&encoded).expect("reparse"),
                    ticket,
                    "{}",
                    path.display()
                );
                assert_eq!(
                    print(&parse(&encoded).expect("parse canonical")).expect("print canonical"),
                    encoded
                );
                if expected.contains(path.to_str().expect("UTF-8 path")) {
                    assert_eq!(
                        encoded,
                        original,
                        "canonical file changed: {}",
                        path.display()
                    );
                }
                if encoded == original {
                    canonical = canonical.checked_add(1).expect("count");
                } else {
                    noncanonical = noncanonical.checked_add(1).expect("count");
                }
            }
        }
        assert_eq!(
            canonical,
            expected.len(),
            "independent canonical classification"
        );
        writeln!(
            std::io::stdout().lock(),
            "corpus round trips: {canonical} byte-identical, {noncanonical} noncanonical"
        )
        .expect("output");
    }
}
