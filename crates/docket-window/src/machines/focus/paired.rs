use super::*;

fn connected() -> Machines {
    let mut machines = Machines::default();
    machines.fixture("list", vec![]);
    machines.selected = Some("work_mac".into());
    machines.visit();
    machines.fixture("connected", vec![]);
    machines.coordinator_fixture(
        Presence::Live {
            address: "t7".into(),
        },
        None,
    );
    machines
}

#[test]
fn missing_chat_starts_once_and_focus_uses_only_a_confirmed_chat() {
    for expected in ["work_mac/t8", "refused", "lost", "wrong-id"] {
        let mut machines = connected();
        let key = Target {
            machine: machines.current().unwrap().clone(),
            project: "project-a".into(),
            id: "coordinator".into(),
            step: false,
        };
        let data = machines.session().unwrap().data.clone().unwrap();
        let c = data.coordinator(&key.project).unwrap();
        let reviewed = Reviewed::Coordinator {
            coordinator_version: c.version.clone(),
            group: c.group.clone(),
        };
        let focus = machines.begin_focus(&key, &reviewed).unwrap();
        assert!(machines.begin_focus(&key, &reviewed).is_none());
        let mut calls = 0;
        let command = focus
            .command(&data, |r| {
                calls += 1;
                assert_eq!(r.store, data.store);
                assert_eq!(r.project, key.project);
                assert_eq!(r.version, c.version);
                assert_eq!(r.target, "coordinator");
                assert_eq!(r.op, "start_chat");
                assert!(matches!(&r.args, remote::Args::Address { address } if address == "t7"));
                if expected == "lost" {
                    return None;
                }
                Some(remote::Receipt {
                    v: 1,
                    id: if expected == "wrong-id" {
                        "other".into()
                    } else {
                        r.id.clone()
                    },
                    store: data.store.clone(),
                    outcome: if expected == "refused" {
                        remote::Outcome::Refused {
                            reason: "disabled".into(),
                        }
                    } else {
                        remote::Outcome::Confirmed {
                            address: Some("t8".into()),
                            version: "paired".into(),
                            at: String::new(),
                            notice: remote::Notice::None,
                        }
                    },
                })
            })
            .unwrap();
        assert_eq!(calls, 1);
        let target = if expected == "work_mac/t8" {
            expected
        } else {
            "work_mac/t7"
        };
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["do", "agent.focus", "--terminal", target]
        );
    }
}

#[test]
fn project_focus_shows_the_verified_chat_here() {
    let mut machines = connected();
    let machine = machines.routes.first().unwrap().clone();
    let data = machines.session_mut().unwrap().data.as_mut().unwrap();
    let version = data.coordinator("project-a").unwrap().version.clone();
    for (chat, expected) in [(Some("t8"), "work_mac/t8"), (None, "work_mac/t7")] {
        data.projects
            .first_mut()
            .unwrap()
            .coordinator
            .as_mut()
            .unwrap()
            .chat = chat.map(str::to_owned);
        let (coordinator, address) =
            qualified(&machine, data, "project-a", &data.store, &version).unwrap();
        assert_eq!(coordinator, "t7");
        let command = focus_command(&address);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["do", "agent.focus", "--terminal", expected]
        );
        assert!(qualified(&machine, data, "project-a", &data.store, "stale").is_none());
    }
}
