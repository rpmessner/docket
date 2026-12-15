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
        store: "a".repeat(32),
        receipts: vec![],
        as_of: remote::now(),
        config: Config::Ok,
        reason: None,
        next: (),
        global: None,
        projects: vec![Project {
            name: "alpha".into(),
            key: "project-a".into(),
            kind: Kind::Repos,
            coordinator: None,
            sections: Sections {
                questions: Section::new(Ok(questions
                    .into_iter()
                    .map(|q| remote::Card::new(q).unwrap())
                    .collect())),
                steps: Section::new(Ok(vec![])),
                step_versions: Some(std::collections::BTreeMap::new()),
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
                    details: remote::PullDetails {
                        approval_version: Some(1),
                        ..remote::PullDetails::default()
                    },
                }])),
            },
        }],
    }
}
#[test]
fn legacy_approval_is_unknown() {
    let p: Pull = serde_json::from_str(r#"{"number":42,"title":"Example","url":"https://github.com/demo/alpha/pull/42","isDraft":false,"headRefName":"topic","baseRefName":"main","headRefOid":"abc","body":"","approved":true}"#).unwrap();
    assert_eq!(p.approval(), None);
}

impl Machines {
    pub(crate) fn pull_fixture(&mut self, conflict: bool) {
        self.fixture("connected", vec![]);
        let data = self.session_mut().unwrap().data.as_mut().unwrap();
        let p = data
            .projects
            .first_mut()
            .unwrap()
            .sections
            .pulls
            .rows
            .as_mut()
            .unwrap()
            .first_mut()
            .unwrap();
        p.oid = "a41bc27".repeat(6).chars().take(40).collect();
        p.body
            .push_str("\n![Project picker](https://github.com/user-attachments/assets/abc)");
        p.details.image_version = Some(p.image_version().unwrap());
        p.details.fix_version = Some(if conflict { "blocked" } else { "clean" }.into());
        p.details.mergeable = Some(if conflict { "CONFLICTING" } else { "MERGEABLE" }.into());
        p.details.files = Some(vec![remote::PullFile {
            path: "src/selection.rs".into(),
            additions: 18,
            deletions: 4,
        }]);
    }
    pub(crate) fn pull_reply(&mut self, outcome: remote::Outcome) {
        let key = self.current().unwrap().clone();
        let id = self.answers.lookup(&key).first().unwrap().clone();
        self.routes = vec![route("core")];
        let s = self.session_mut().unwrap();
        let mut data = s.data.clone().unwrap();
        data.receipts = vec![remote::Receipt {
            v: 1,
            id,
            store: data.store.clone(),
            outcome,
        }];
        s.apply(Event::Refresh, None);
        s.finish(s.generation, Ok(data));
        assert!(self.reconcile(&key).is_empty());
    }
    pub(crate) fn restart_answers(&mut self, dir: &std::path::Path) {
        self.answers = super::decisions::Answers::default();
        self.answers.open(dir);
    }
    pub(crate) fn draft_text(
        &mut self,
        cx: &mut gpui::Context<crate::Shell>,
        text: Option<&str>,
    ) -> String {
        let (_, editor) = self.answers.editors.values().next().unwrap();
        if let Some(text) = text {
            editor.update(cx, |e, cx| {
                e.text = text.into();
                cx.notify();
            });
        }
        editor.read(cx).text.clone()
    }
    pub(crate) fn intent(&self) -> String {
        serde_json::to_string(self.answers.rows.first().unwrap().request.as_ref().unwrap()).unwrap()
    }
    pub(crate) fn lookup_answer(
        &mut self,
        q: &Question,
        outcome: remote::Outcome,
    ) -> Vec<remote::Request> {
        let key = self.current().unwrap().clone();
        let id = self.answers.lookup(&key).first().unwrap().clone();
        let mut data = snapshot(vec![q.clone()]);
        data.receipts.push(remote::Receipt {
            v: 1,
            id,
            store: data.store.clone(),
            outcome,
        });
        self.routes = vec![route("core")];
        let s = self.session_mut().unwrap();
        s.apply(Event::Refresh, None);
        s.finish(s.generation, Ok(data));
        self.reconcile(&key)
    }
    pub(crate) fn step_fixture(
        &mut self,
        step: Option<&docket_core::steps::OwnerStep>,
        reply: Option<remote::Outcome>,
    ) {
        let key = self.current().unwrap().clone();
        let mut data = snapshot(vec![]);
        let sections = &mut data.projects.first_mut().unwrap().sections;
        sections.steps = Section::new(Ok(step.cloned().into_iter().collect()));
        sections.step_versions = step.map(|r| {
            std::collections::BTreeMap::from([(r.id.clone(), remote::step_version(r).unwrap())])
        });
        if let Some(outcome) = reply {
            data.receipts.push(remote::Receipt {
                v: 1,
                id: self.answers.lookup(&key).first().unwrap().clone(),
                store: data.store.clone(),
                outcome,
            });
        }
        self.routes = vec![route("core")];
        let s = self.session_mut().unwrap();
        s.apply(Event::Refresh, None);
        s.finish(s.generation, Ok(data));
        assert!(self.reconcile(&key).is_empty());
    }
    pub(crate) fn change_before_focus(&mut self) {
        let session = self.session_mut().unwrap();
        let mut next = session.data.clone().unwrap();
        let project = next.projects.first_mut().unwrap();
        project.coordinator.as_mut().unwrap().presence = remote::Presence::Live {
            address: "t9".into(),
        };
        session.focus_failure = false;
        session.focus_observed = Some(next);
    }
    pub(crate) fn recorded_focus(&mut self) -> Vec<String> {
        let session = self.session_mut().unwrap();
        session.focus_failure = true;
        std::mem::take(&mut session.focus_calls)
    }
    pub(crate) fn coordinator_fixture(
        &mut self,
        presence: remote::Presence,
        reply: Option<remote::Outcome>,
    ) {
        let key = self.current().unwrap().clone();
        let mut data = snapshot(vec![]);
        let candidates = if presence == remote::Presence::Choose {
            vec![docket_core::coordinator::link::Session {
                address: "t7".into(),
                name: "alpha".into(),
                program: "pi".into(),
                created_ms: None,
                labelled: true,
            }]
        } else {
            vec![]
        };
        data.projects.first_mut().unwrap().coordinator = Some(remote::Coordinator {
            version: format!("{presence:?}"),
            group: "alpha".into(),
            launch_enabled: true,
            presence,
            covered: None,
            warning: None,
            candidates,
        });
        if let Some(outcome) = reply {
            data.receipts.push(remote::Receipt {
                v: 1,
                id: self.answers.lookup(&key).first().unwrap().clone(),
                store: data.store.clone(),
                outcome,
            });
        }
        let s = self.session_mut().unwrap();
        s.apply(Event::Refresh, None);
        s.finish(s.generation, Ok(data));
        assert!(self.reconcile(&key).is_empty());
    }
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
        assert!(self.reconcile(&route("core").key).is_empty());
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
