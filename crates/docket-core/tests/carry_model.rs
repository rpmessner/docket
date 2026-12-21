#[cfg(test)]
mod tests {
    use docket_core::pull::carry::{Carry, Commit, Graph, Merged, carry};
    use std::{collections::BTreeSet, io};

    const LIMIT: usize = 64;
    const OVER_LIMIT: usize = 65;
    const EXHAUSTIVE_DEPTH: usize = 3;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Link {
        Clean,
        Edited,
        Conflict,
        OffBase,
        BaseUnreadable,
        MergeUnreadable,
        CommitUnreadable,
        Root,
        Ordinary,
        Octopus,
    }

    const LINKS: [Link; 10] = [
        Link::Clean,
        Link::Edited,
        Link::Conflict,
        Link::OffBase,
        Link::BaseUnreadable,
        Link::MergeUnreadable,
        Link::CommitUnreadable,
        Link::Root,
        Link::Ordinary,
        Link::Octopus,
    ];

    #[derive(Clone, Copy, Debug)]
    struct Step {
        link: Link,
        first_parent_approved: bool,
    }

    #[derive(Clone, Copy, Debug)]
    enum Paths {
        Unreadable,
        Names(&'static [&'static str]),
    }

    impl Paths {
        fn read(self) -> io::Result<BTreeSet<String>> {
            match self {
                Self::Unreadable => Err(unreadable()),
                Self::Names(names) => Ok(names.iter().copied().map(str::to_owned).collect()),
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct PictureCheck {
        visual: bool,
        approved_distance: usize,
        changed: Paths,
        own: Paths,
    }

    const NON_VISUAL: PictureCheck = PictureCheck {
        visual: false,
        approved_distance: 0,
        changed: Paths::Unreadable,
        own: Paths::Unreadable,
    };

    struct Spine<'a> {
        steps: &'a [Step],
        pictures: PictureCheck,
    }

    fn unreadable() -> io::Error {
        io::Error::other("unreadable in carry model")
    }

    fn position(oid: &str, prefix: &str) -> io::Result<usize> {
        oid.strip_prefix(prefix)
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_error| unreadable())
    }

    fn head(distance: usize) -> String {
        format!("H{distance}")
    }

    fn merge_tree(distance: usize) -> String {
        format!("tree-{distance}")
    }

    impl Graph for Spine<'_> {
        fn commit(&mut self, oid: &str) -> io::Result<Commit> {
            let distance = position(oid, "H")?;
            let link = self
                .steps
                .get(distance)
                .map_or(Link::Root, |step| step.link);
            let first = || distance.checked_add(1).map(head).ok_or_else(unreadable);
            let parents = match link {
                Link::CommitUnreadable => return Err(unreadable()),
                Link::Root => Vec::new(),
                Link::Ordinary => vec![first()?],
                Link::Octopus => vec![first()?, format!("B{distance}"), "extra".to_owned()],
                Link::Clean
                | Link::Edited
                | Link::Conflict
                | Link::OffBase
                | Link::BaseUnreadable
                | Link::MergeUnreadable => vec![first()?, format!("B{distance}")],
            };
            let tree = if link == Link::Edited {
                format!("edited-{distance}")
            } else {
                merge_tree(distance)
            };
            Ok(Commit { tree, parents })
        }

        fn on_base_line(&mut self, oid: &str) -> io::Result<bool> {
            let distance = position(oid, "B")?;
            let link = self.steps.get(distance).ok_or_else(unreadable)?.link;
            match link {
                Link::BaseUnreadable => Err(unreadable()),
                Link::OffBase => Ok(false),
                Link::Clean
                | Link::Edited
                | Link::Conflict
                | Link::MergeUnreadable
                | Link::CommitUnreadable
                | Link::Root
                | Link::Ordinary
                | Link::Octopus => Ok(true),
            }
        }

        fn merge(&mut self, ours: &str, theirs: &str) -> io::Result<Merged> {
            let distance = position(theirs, "B")?;
            if position(ours, "H")?.checked_sub(1) != Some(distance) {
                return Err(unreadable());
            }
            match self.steps.get(distance).ok_or_else(unreadable)?.link {
                Link::Conflict => Ok(Merged::Conflict),
                Link::MergeUnreadable => Err(unreadable()),
                Link::Clean
                | Link::Edited
                | Link::OffBase
                | Link::BaseUnreadable
                | Link::CommitUnreadable
                | Link::Root
                | Link::Ordinary
                | Link::Octopus => Ok(Merged::Clean {
                    tree: merge_tree(distance),
                }),
            }
        }

        fn changed(&mut self, from: &str, to: &str) -> io::Result<BTreeSet<String>> {
            if to != "H0" {
                return Err(unreadable());
            }
            self.approved_endpoint(from)?;
            self.pictures.changed.read()
        }

        fn own(&mut self, approved: &str) -> io::Result<BTreeSet<String>> {
            self.approved_endpoint(approved)?;
            self.pictures.own.read()
        }
    }

    impl Spine<'_> {
        fn approved_endpoint(&self, oid: &str) -> io::Result<()> {
            if position(oid, "H")? == self.pictures.approved_distance {
                Ok(())
            } else {
                Err(unreadable())
            }
        }
    }

    fn eligible_prefix(steps: &[Step]) -> Option<usize> {
        (1..=LIMIT).find(|distance| {
            steps.get(..*distance).is_some_and(|prefix| {
                prefix.last().is_some_and(|last| last.first_parent_approved)
                    && prefix.iter().all(|step| step.link == Link::Clean)
            })
        })
    }

    fn verify(steps: &[Step], pictures: PictureCheck) {
        let nearest = eligible_prefix(steps);
        let pictures_allow = !pictures.visual
            || matches!((pictures.changed, pictures.own), (Paths::Names(changed), Paths::Names(own))
                if changed.iter().all(|path| !own.contains(path)));
        let expected = nearest.filter(|_| pictures_allow).map(|distance| Carry {
            approved_head: head(distance),
            second_parents: (0..distance).map(|step| format!("B{step}")).collect(),
        });
        let mut spine = Spine { steps, pictures };
        let actual = carry(
            &mut spine,
            "H0",
            |oid| {
                let Ok(distance) = position(oid, "H") else {
                    return false;
                };
                distance
                    .checked_sub(1)
                    .and_then(|index| steps.get(index))
                    .is_some_and(|step| step.first_parent_approved)
            },
            || pictures.visual,
        );
        let agrees = match (&actual, &expected) {
            (Ok(carried), Some(wanted)) => carried == wanted,
            (Err(_), None) => true,
            _ => false,
        };
        assert!(
            agrees,
            "H0 first-parent steps ({} total; omitted steps are clean and unapproved): {:?}; \
             pictures: {pictures:?}; nearest clean approved endpoint: {nearest:?}; expected {expected:?}, got {actual:?}",
            steps.len(),
            steps
                .iter()
                .enumerate()
                .filter(|(_, step)| step.link != Link::Clean || step.first_parent_approved)
                .collect::<Vec<_>>()
        );
    }

    fn enumerate(steps: &mut Vec<Step>, remaining: usize) {
        if let Some(remaining) = remaining.checked_sub(1) {
            for link in LINKS {
                for first_parent_approved in [false, true] {
                    steps.push(Step {
                        link,
                        first_parent_approved,
                    });
                    enumerate(steps, remaining);
                    assert!(steps.pop().is_some());
                }
            }
        } else {
            verify(steps, NON_VISUAL);
        }
    }

    #[test]
    fn all_short_spines_and_owner_approval_placements() {
        for depth in 0..=EXHAUSTIVE_DEPTH {
            enumerate(&mut Vec::new(), depth);
        }
    }

    #[test]
    fn each_distance_and_each_single_fault_at_the_chain_limit() {
        for approved_distance in 1..=OVER_LIMIT {
            let mut steps: Vec<Step> = (1..=OVER_LIMIT)
                .map(|distance| Step {
                    link: Link::Clean,
                    first_parent_approved: distance == approved_distance,
                })
                .collect();
            verify(&steps, NON_VISUAL);
            for index in 0..steps.len() {
                for link in LINKS.into_iter().filter(|link| *link != Link::Clean) {
                    steps.get_mut(index).expect("step in spine").link = link;
                    verify(&steps, NON_VISUAL);
                }
                steps.get_mut(index).expect("step in spine").link = Link::Clean;
            }
        }
        verify(
            &[Step {
                link: Link::Clean,
                first_parent_approved: false,
            }; OVER_LIMIT],
            NON_VISUAL,
        );
    }

    #[test]
    fn all_visual_path_sets_at_each_short_approved_endpoint() {
        let paths = [
            Paths::Unreadable,
            Paths::Names(&[]),
            Paths::Names(&["src/a"]),
            Paths::Names(&["src/b"]),
            Paths::Names(&["src/a", "src/b"]),
        ];
        for approved_distance in 1..=EXHAUSTIVE_DEPTH {
            let steps: Vec<Step> = (1..=EXHAUSTIVE_DEPTH)
                .map(|distance| Step {
                    link: Link::Clean,
                    first_parent_approved: distance >= approved_distance,
                })
                .collect();
            for visual in [false, true] {
                for changed in paths {
                    for own in paths {
                        verify(
                            &steps,
                            PictureCheck {
                                visual,
                                approved_distance,
                                changed,
                                own,
                            },
                        );
                    }
                }
            }
        }
    }
}
