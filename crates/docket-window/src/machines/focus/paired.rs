use super::*;

#[test]
fn project_focus_shows_the_verified_chat_here() {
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
        let command = show(&address);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["do", "agent.focus", "--terminal", expected]
        );
        assert!(qualified(&machine, data, "project-a", &data.store, "stale").is_none());
    }
}
