use super::*;

// Pick snapshots are independent of the Markdown parser. The proposal pictures
// stand in for the distinct mockups in the origin-validated question records.
fn published(source: &str, ticket: &str, identity: &str, names: &[&str], base: &str, head: &str) {
    let pick = Pick {
        identity: identity.into(),
        answered: Some("2026-12-15".into()),
        changes: names.iter().map(|s| (*s).into()).collect(),
        new_changes: BTreeSet::new(),
        proposal_images: names
            .iter()
            .map(|name| fixture_image("rpmessner/docket", ticket, name, "mock"))
            .collect(),
    };
    let designs = Designs {
        marked: BTreeMap::from([(ticket.into(), Some(pick))]),
        known: BTreeSet::from([ticket.into()]),
        ..Designs::default()
    };
    let line = designs.verify_design(&format!("{ticket} {identity}"));
    assert!(line.gaps.is_empty(), "{line:?}");
    let review = designs.check_body(source, base, head, &[ticket]);
    assert!(review.gaps.is_empty(), "{ticket}: {:?}", review.gaps);
    assert_eq!(
        review,
        designs.check(source, ticket, "rpmessner/docket", base, head)
    );
}

#[test]
fn december_15_bodies() {
    published(
        include_str!("../../../tests/fixtures/design/l4f.body"),
        "docket-l4f",
        "docket-q-5de2de40d013db4f 15bfd4a6c94dfa7252411d36ef9a1174e47b3a19820cad358939543792d7a3bf Marks everywhere",
        &[
            "rest-658",
            "rest-1198",
            "overflow-658",
            "overflow-1198",
            "menu-658",
            "menu-1198",
        ],
        "b6527d180fd1ad76ffb6688e7f2aba1f57caf905",
        "1ed191b892de002d36e759de8c1a5251470b850e",
    );
    published(
        include_str!("../../../tests/fixtures/design/qy5.body"),
        "docket-qy5",
        "docket-q-4a1f98a30ee34662 7db169982287cde4ca9ad66c0aacd8bcfafab7dae8599e0bf5c552148409f020 Checkbox",
        &["compact", "wide"],
        "622805f2236d38a598f8c36bcf433ea7d2277228",
        "36f4a6cdb1eb0303eea200a73506457463ea3a6a",
    );
    published(
        include_str!("../../../tests/fixtures/design/ho9.body"),
        "docket-ho9",
        "docket-q-724c37e4c9411e06 aa3f7bcba7429149ff83cc391ef3de564c6fc596979892390b02fbd978cbbcd3 Menu, numbers on hover, Approved stays below",
        &[
            "reader-658",
            "reader-1198",
            "numbers-658",
            "numbers-1198",
            "approved-658",
            "approved-1198",
        ],
        "3b661f4a68712a1a4203917d413e2d1c026f909b",
        "09c9ec0cd46d23d5dbb032bbb6150fb0a0f8b2ab",
    );
    published(
        include_str!("../../../tests/fixtures/design/7vd.body"),
        "docket-7vd",
        "docket-q-c6493df60decd955 b18c9d368f8d08c6a1af5b8edba4cb104cd90e6b0d30163138fef7c84857e97a Choose a project",
        &["steps-658", "steps-1198", "approvals-658", "approvals-1198"],
        "36b32670b27d0f91d8d89bbf427ad718741427bb",
        "17ade3e69905f9fbc8edec292f70eaa2e0576fe2",
    );
    published(
        include_str!("../../../tests/fixtures/design/3v5.body"),
        "docket-3v5",
        "docket-q-c00ecc3fd8c9bf46 4a7fe0b72f73fc65812548a416daf2d4270f235ec38eff1b99edbf4a8e9d2220 Sign beside the state",
        &["narrow3", "wide3"],
        "79efb64868cffbc20651bf92ee64df5141b16d8d",
        "d14697a9525d0b0e71d9d2018781d8930af5a1b5",
    );
    published(
        include_str!("../../../tests/fixtures/design/bmw.body"),
        "docket-bmw",
        "docket-q-6966f188c8d74d7f 6751eb95d47a431fe16abf83f222693af78877c7263135e628c35717e66f0601 Summary",
        &["passed-658", "passed-1198", "problem-658", "problem-1198"],
        "79efb64868cffbc20651bf92ee64df5141b16d8d",
        "ca9fece4e4ddaddadd2056fe1fedf10619c2b48d",
    );
    published(
        include_str!("../../../tests/fixtures/design/khr.body"),
        "docket-khr",
        "docket-q-465fce1aa82f4c1a 10ed870992f07d0223e09e20d063d26516f977940a29d14dab07332108d3eef3 Inline",
        &["open-658", "open-1198", "result-658", "result-1198"],
        "eeeefc11849af2fe92570869cc8eb4d13b2c4b0b",
        "1fe61bcd38dfab212a2b3658c137d05eb8bf3c7f",
    );
}
