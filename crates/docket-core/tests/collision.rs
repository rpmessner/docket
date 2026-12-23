//! The pure record-only verdict used by the slot reader.
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        JobKind,
        collision::{Claim, CollisionInput, CollisionVerdict, Footprint, Missing, Target, intent},
    };
    use std::collections::{BTreeMap, BTreeSet};

    fn paths(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn target(repo: &str, branch: &str) -> Target {
        Target {
            repo: repo.into(),
            branch: branch.into(),
        }
    }

    fn claim(id: &str, target: Target, names: &[&str]) -> Claim {
        Claim {
            source: id.into(),
            owners: paths(&[id]),
            target,
            active: false,
            footprint: Footprint::known(paths(names)),
            head: None,
        }
    }

    #[test]
    fn declarations_are_literal_and_confined_to_touches() {
        let declared = intent(
            "## Why now\nPaths:\n- no.rs\n## Touches\nPaths:\n- src/File.rs\n- `a filename.rs`\n- tickets/docket-a.md\n\nOther prose.\n## Leaves alone\nPaths:\n- no.rs\n",
        );
        assert_eq!(
            declared,
            Footprint::known(paths(&["src/File.rs", "a filename.rs"]))
        );
        for unsupported in [
            "Paths: src/a.rs",
            "Paths:\n- src/",
            "Paths:\n- ../a.rs",
            "Paths:\n- /tmp/a.rs",
            "Paths:\n",
            "The pull module",
        ] {
            assert!(
                !intent(&format!("## Touches\n{unsupported}\n")).complete,
                "{unsupported}"
            );
        }
    }

    #[test]
    fn declared_records_do_not_turn_a_known_scope_into_unknown_intent() {
        assert_eq!(
            intent("## Touches\nPaths:\n- tickets/docket-a.md\n- builds/docket-a/report.md\n"),
            Footprint::known(BTreeSet::new())
        );
    }

    #[test]
    fn own_claims_and_other_landing_targets_are_not_rivals() {
        let ours = target("org/repo", "work");
        let claims = [
            claim("docket-a", ours.clone(), &["pull.rs"]),
            claim("other-a", target("org/other", "work"), &["pull.rs"]),
            claim("docket-b", target("org/repo", "release"), &["pull.rs"]),
        ];
        let input = CollisionInput {
            ticket: "docket-a",
            job: JobKind::New,
            target: Some(&ours),
            tip: None,
            roster_at: None,
            footprint: &Footprint::known(paths(&["pull.rs"])),
            missing: &BTreeSet::new(),
            claims: &claims,
            before_round: &BTreeMap::new(),
        };
        assert_eq!(input.verdict(), CollisionVerdict::Clear);
    }

    #[test]
    fn incomplete_footprints_are_distinct_from_an_unavailable_roster() {
        let ours = target("org/repo", "work");
        let unknown = Claim {
            footprint: Footprint::default(),
            ..claim("docket-b", ours.clone(), &[])
        };
        let claims = [unknown];
        let input = CollisionInput {
            ticket: "docket-a",
            job: JobKind::New,
            target: Some(&ours),
            tip: None,
            roster_at: None,
            footprint: &Footprint::known(paths(&["pull.rs"])),
            missing: &BTreeSet::new(),
            claims: &claims,
            before_round: &BTreeMap::new(),
        };
        assert!(matches!(
            input.verdict(),
            CollisionVerdict::UnknownFootprint {
                candidate: false,
                ..
            }
        ));
        assert_eq!(
            CollisionInput {
                missing: &BTreeSet::from([Missing::PullRoster]),
                ..input
            }
            .verdict(),
            CollisionVerdict::UnavailableRoster {
                missing: BTreeSet::from([Missing::PullRoster])
            }
        );
        assert_eq!(
            CollisionInput {
                claims: &[],
                footprint: &Footprint::default(),
                ..input
            }
            .verdict(),
            CollisionVerdict::UnknownFootprint {
                candidate: true,
                blockers: Vec::new()
            }
        );
        assert_eq!(
            CollisionInput {
                footprint: &Footprint::known(BTreeSet::new()),
                ..input
            }
            .verdict(),
            CollisionVerdict::Clear
        );
    }

    #[test]
    fn finishing_only_excuses_known_pre_round_paths_of_inactive_siblings() {
        let ours = target("org/repo", "work");
        let sibling = claim("docket-b", ours.clone(), &["old.rs", "new.rs"]);
        let claims = [sibling.clone()];
        let before = BTreeMap::from([("docket-b".into(), paths(&["old.rs"]))]);
        let input = CollisionInput {
            ticket: "docket-a",
            job: JobKind::FixRound,
            target: Some(&ours),
            tip: None,
            roster_at: None,
            footprint: &Footprint::known(paths(&["old.rs", "new.rs"])),
            missing: &BTreeSet::new(),
            claims: &claims,
            before_round: &before,
        };
        let CollisionVerdict::ExactOverlap { blockers, .. } = input.verdict() else {
            panic!("new path must count");
        };
        assert_eq!(blockers.first().unwrap().paths, paths(&["new.rs"]));
        let old = Footprint::known(paths(&["old.rs"]));
        let baseline = CollisionInput {
            footprint: &old,
            ..input
        };
        assert_eq!(baseline.verdict(), CollisionVerdict::Clear);
        assert!(matches!(
            CollisionInput {
                job: JobKind::New,
                ..baseline
            }
            .verdict(),
            CollisionVerdict::ExactOverlap { .. }
        ));
        assert!(matches!(
            CollisionInput {
                claims: &[Claim {
                    active: true,
                    ..sibling.clone()
                }],
                ..baseline
            }
            .verdict(),
            CollisionVerdict::ExactOverlap { .. }
        ));
        assert!(matches!(
            CollisionInput {
                claims: &[Claim {
                    footprint: Footprint::default(),
                    ..sibling
                }],
                ..baseline
            }
            .verdict(),
            CollisionVerdict::UnknownFootprint { .. }
        ));
    }
}
