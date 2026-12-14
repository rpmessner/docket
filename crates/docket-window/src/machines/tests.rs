use super::{Event, Identity, Machine, Machines, Problem, State};
use docket_core::{
    question::Question,
    remote::{self, Config, Kind, Overview, Project, Pull, Section, Sections},
};
use std::time::{Duration, SystemTime};
fn route(id: &str) -> Machine {
    Machine {
        name: "work_mac".into(),
        key: Identity {
            id: id.into(),
            session: None,
        },
        state: "connected".into(),
        since_ms: None,
    }
}
fn snapshot(questions: Vec<Question>) -> Overview {
    Overview {
        v: 1,
        as_of: remote::now(),
        config: Config::Ok,
        reason: None,
        next: (),
        projects: vec![Project {
            name: "alpha".into(),
            key: "project-a".into(),
            kind: Kind::Repos,
            sections: Sections {
                questions: Section::new(Ok(questions)),
                steps: Section::new(Ok(vec![])),
                go: Section::new(Ok(vec![])),
                pulls: Section::new(Ok(vec![Pull {
                    number: 42,
                    title: "Keep the selected project".into(),
                    url: "https://github.com/demo/alpha/pull/42".into(),
                    draft: false,
                    head: "restore-view".into(),
                    base: "main".into(),
                    oid: "abc".into(),
                    body: "Restore the last selection when the window opens.".into(),
                    approved: Some(false),
                }])),
            },
        }],
    }
}
impl Machines {
    pub(crate) fn fixture(&mut self, mode: &str, questions: Vec<Question>) {
        let mut machine = route("core");
        if mode == "offline" {
            machine.state = "unreachable".into();
            let loss = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .saturating_sub(Duration::from_secs(12));
            machine.since_ms = Some(u64::try_from(loss.as_millis()).unwrap());
        }
        let jobs = self.observe(Some(vec![machine]));
        if matches!(mode, "list" | "offline") {
            return;
        }
        let session = self.session_mut().unwrap();
        if jobs.is_empty() {
            session.apply(Event::Refresh, None);
        }
        let reply = match mode {
            "missing" => Err(Problem::Missing),
            "old" => Err(Problem::Old),
            "stale" => {
                session.received = SystemTime::now().checked_sub(Duration::from_secs(90));
                Err(Problem::Failed("Read timed out"))
            }
            _ => Ok(snapshot(questions)),
        };
        session.finish(session.generation, reply);
    }
}
#[test]
fn replacement_cannot_inherit_a_session_or_install_an_old_reply() {
    let mut machines = Machines {
        selected: Some("work_mac".into()),
        ..Default::default()
    };
    let mut old = route("a");
    let jobs = machines.observe(Some(vec![old.clone()]));
    let (_, generation) = jobs.first().unwrap();
    assert!(machines.observe(Some(vec![old.clone()])).is_empty());
    old.name = "renamed".into();
    machines.observe(Some(vec![old.clone()]));
    assert_eq!(machines.selected.as_deref(), Some("renamed"));
    old.state = "unreachable".into();
    machines.observe(Some(vec![old.clone()]));
    let s = machines.session_mut().unwrap();
    s.finish(*generation, Ok(snapshot(vec![])));
    assert!(s.data.is_none());
    assert_eq!(s.state, State::Offline);
    s.prefs.pins.insert("alpha".into());
    old.key.id = "b".into();
    machines.observe(Some(vec![old]));
    assert!(machines.session().unwrap().prefs.pins.is_empty());
}
