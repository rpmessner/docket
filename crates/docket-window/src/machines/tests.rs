use super::{Event, Identity, Machine, Machines, Problem, State};
use docket_core::{
    question::Question,
    remote::{self, Config, Kind, Overview, Project, Pull, Section, Sections},
};
use std::time::{Duration, Instant, SystemTime};

#[test]
fn a_saved_remote_timeline_view_opens_on_triage() {
    let saved = r#"{"view":"Timeline","selection":null}"#;
    let place: super::TicketPlace = serde_json::from_str(saved).unwrap();
    assert_eq!(place.active(), Some(super::Finder::Triage));
    assert_eq!(serde_json::to_value(place).unwrap()["view"], "Triage");
}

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
        ticket_version: Some(1),
        home_version: None,
        triage_version: None,
        signed_approval_version: None,
        revision: None,
        v: 1,
        store: "a".repeat(32),
        receipts: vec![],
        as_of: remote::now(),
        config: Config::Ok,
        reason: None,
        next: (),
        global: None,
        allocation_version: None,
        projects: vec![Project {
            name: "alpha".into(),
            key: "project-a".into(),
            kind: Kind::Repos,
            coordinator: None,
            sections: Sections {
                outcomes: Some(Section::new(Ok(vec![]))),
                outcome_notifications: Some(true),
                approvals: None,
                tickets: None,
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
fn desk_snapshot(questions: Vec<Question>) -> Overview {
    let mut data = snapshot(questions);
    for project in &mut data.projects {
        project.sections.tickets = Some(Section::new(Ok(vec![])));
    }
    data
}
#[test]
fn legacy_approval_is_unknown() {
    let p: Pull = serde_json::from_str(r#"{"number":42,"title":"Example","url":"https://github.com/demo/alpha/pull/42","isDraft":false,"headRefName":"topic","baseRefName":"main","headRefOid":"abc","body":"","approved":true}"#).unwrap();
    assert_eq!(p.approval(), None);
}

impl Machines {
    pub(crate) fn fix_candidate_fixture(&mut self, alias: &str, address: &str, url: &str) {
        let machine = Machine {
            name: alias.into(),
            ..route(alias)
        };
        let mut data = snapshot(vec![]);
        let project = data.projects.first_mut().unwrap();
        project.coordinator = Some(remote::Coordinator {
            version: "1".into(),
            group: String::new(),
            launch_enabled: false,
            presence: remote::Presence::Live {
                address: address.into(),
            },
            chat: None,
            issue_chats: None,
            covered: None,
            warning: None,
            candidates: vec![],
        });
        project.sections.pulls.rows.as_mut().unwrap()[0].url = url.into();
        let mut session = super::Session::new(super::Preferences::default());
        assert!(session.apply(Event::Refresh, None));
        session.finish(session.generation, Ok(data));
        assert_eq!(session.state, State::Connected);
        self.sessions.insert(machine.key.clone(), session);
        self.routes.push(machine);
    }

    pub(crate) fn signed_pull_setup(&mut self, recording_name: &str) {
        self.selected = Some("work_mac".into());
        self.pull_fixture(false);
        self.routes.first_mut().unwrap().name = recording_name.into();
        self.selected = Some(recording_name.into());
        self.signed_approvals = super::signed_approval::SignedApprovals::default();
    }

    pub(crate) fn signed_pull_disconnect(&mut self) {
        let key = self.current().unwrap().clone();
        self.signed_approvals.on_disconnect(&key);
    }

    pub(crate) fn signed_pull_reset(&mut self) {
        self.signed_approvals.attempts.clear();
    }

    pub(crate) fn rename_selected_machine(&mut self, name: &str) {
        self.routes.first_mut().unwrap().name = name.into();
        self.selected = Some(name.into());
    }

    /// Open the Rule 1 gate for this test only; production stays closed.
    pub(crate) fn signed_gate_open_for_test(&mut self) {
        self.signed_approvals.gate =
            docket_core::pull::signed::DeploymentGate::verified_for_provider("test-provider");
    }

    pub(crate) fn signed_pull_fixture(&mut self, recording_name: &str, approving_name: &str) {
        self.selected = Some("work_mac".into());
        self.pull_fixture(false);
        self.routes.first_mut().unwrap().name = recording_name.into();
        self.selected = Some(recording_name.into());
        let data = self.session_mut().unwrap().data.as_mut().unwrap();
        let project = data.projects.first_mut().unwrap();
        project.name = "docket".into();
        self.attach_signed_review(recording_name, approving_name);
    }

    pub(crate) fn attach_signed_review(&mut self, recording_name: &str, approving_name: &str) {
        use docket_core::pull::signed::{
            DeploymentGate, Direction, MemoryKeyProvider, PairTranscript, PullLifecycle,
            ReviewSnapshot, SignedReview,
            pair::{build_record, new_contribution},
        };
        let machine_id = self.current().unwrap().clone();
        let data = self.session_mut().unwrap().data.as_mut().unwrap();
        data.signed_approval_version = Some(1);
        let store = data.store.clone();
        let project = data.projects.first_mut().unwrap();
        let project_name = project.name.clone();
        let pull = project
            .sections
            .pulls
            .rows
            .as_mut()
            .unwrap()
            .first_mut()
            .unwrap();
        pull.url = "https://github.com/demo/docket/pull/42".into();

        let app_keys = MemoryKeyProvider::new();
        let rec_keys = MemoryKeyProvider::new();
        let now: jiff::Timestamp = "2026-12-17T14:32:00Z".parse().unwrap();
        let app_c = new_contribution(
            Direction::Approving,
            approving_name,
            "ep-app",
            "k-app",
            &store,
            vec![project_name.clone()],
            &app_keys,
        )
        .unwrap();
        let rec_c = new_contribution(
            Direction::Recording,
            recording_name,
            "ep-rec",
            "k-rec",
            &store,
            vec![project_name.clone()],
            &rec_keys,
        )
        .unwrap();
        let transcript = PairTranscript::build(
            1,
            app_c.clone(),
            &app_c.commitment().unwrap(),
            rec_c.clone(),
            &rec_c.commitment().unwrap(),
            now,
        )
        .unwrap();
        let ac = transcript.sign_confirmation(&app_keys, "k-app").unwrap();
        let rc = transcript.sign_confirmation(&rec_keys, "k-rec").unwrap();
        let app_pair = build_record(
            &transcript,
            Direction::Approving,
            "k-app",
            ac.clone(),
            rc.clone(),
        )
        .unwrap();
        let rec_pair = build_record(&transcript, Direction::Recording, "k-rec", ac, rc).unwrap();
        let snapshot = ReviewSnapshot {
            store: store.clone(),
            project: project_name,
            target: pull.url.clone(),
            head: pull.oid.clone(),
            base_ref: pull.base.clone(),
            base_oid: "b".repeat(40),
            branch: pull.head.clone(),
            title: pull.title.clone(),
            body: pull.body.clone(),
            files: vec!["src/selection.rs".into()],
            lifecycle: PullLifecycle::Open,
            checks: vec![],
            conflicts: false,
            approved: false,
            design: vec![],
        };
        pull.details.signed_review =
            Some(SignedReview::sign(snapshot, &rec_pair, &rec_keys).unwrap());
        let data_clone = data.clone();
        self.signed_approvals.gate = DeploymentGate::verified_for_provider("test-provider");
        self.signed_approvals
            .pairings
            .insert((machine_id.clone(), store), app_pair);
        self.signed_approvals
            .observe(&machine_id, recording_name, true, &data_clone);
    }

    pub(crate) fn signed_pull_outcome(&mut self, outcome: remote::Outcome) {
        let machine_id = self.current().unwrap().clone();
        let store = self.session().unwrap().data.as_ref().unwrap().store.clone();
        let action_id = self
            .signed_approvals
            .attempts
            .values()
            .find_map(|a| a.action_id.clone())
            .unwrap();
        let receipt = remote::Receipt {
            v: 1,
            store: store.clone(),
            id: action_id,
            outcome,
        };
        self.signed_approvals
            .reconcile_receipt(&machine_id, &store, &receipt);
    }

    pub(crate) fn pull_fixture(&mut self, conflict: bool) {
        self.fixture("connected", vec![]);
        self.populate_pull(conflict);
    }

    pub(crate) fn populate_pull(&mut self, conflict: bool) {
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
            .push_str("\n![Chart preview](https://github.com/user-attachments/assets/abc)");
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
        let mut data = desk_snapshot(vec![q.clone()]);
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
        let mut data = desk_snapshot(vec![]);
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
        let mut data = desk_snapshot(vec![]);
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
            chat: None,
            issue_chats: Some(std::collections::BTreeMap::new()),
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
    pub(crate) fn strip_fixture(&mut self, names: &[&str]) {
        self.strip_fixture_with_state(names, "connected");
    }

    pub(crate) fn strip_fixture_with_state(&mut self, names: &[&str], state: &str) {
        self.use_legacy_ui(true);
        self.observe(Some(
            names
                .iter()
                .map(|name| Machine {
                    name: (*name).into(),
                    key: Identity {
                        id: (*name).into(),
                        session: None,
                    },
                    state: state.into(),
                    since_ms: None,
                })
                .collect(),
        ));
    }

    pub(crate) fn fixture(&mut self, mode: &str, questions: Vec<Question>) {
        self.use_legacy_ui(true);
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
            _ => Ok(desk_snapshot(questions)),
        };
        session.finish(session.generation, reply);
        assert!(self.reconcile(&route("core").key).is_empty());
    }
}
fn examples(
    template: &remote::TicketRow,
    prefix: &str,
    titles: [&str; 4],
) -> Section<remote::TicketRow> {
    let states = [("ready", 2), ("building", 1), ("blocked", 1), ("closed", 3)];
    Section::new(Ok(titles
        .into_iter()
        .zip(states)
        .enumerate()
        .map(|(i, (title, (state, priority)))| {
            let mut row = template.clone();
            row.id = format!("{prefix}-{}", i.saturating_add(1));
            row.priority = priority;
            row.state = state.into();
            row.status = match state {
                "building" => "in_progress",
                "closed" => "closed",
                _ => "open",
            }
            .into();
            row.title = title.into();
            if state == "blocked" {
                row.blocked_by = vec![format!("{prefix}-2")];
            }
            row
        })
        .collect()))
}

impl Machines {
    pub(crate) fn triage_reader_fixture(&mut self, page: remote::TriagePage) {
        self.selected = Some("work_mac".into());
        self.fixture("ready", vec![]);
        self.routes.first_mut().unwrap().name = "Boathouse".into();
        self.selected = Some("Boathouse".into());
        let session = self.session_mut().unwrap();
        session.data.as_mut().unwrap().triage_version = Some(1);
        session.prefs.page.tickets.view = Some(super::Finder::Triage);
        session.triage.finish(Some(page), SystemTime::UNIX_EPOCH);
        session.state = State::Offline;
    }

    pub(crate) fn studio_footer(&mut self, choose: bool) {
        let s = self.session_mut().unwrap();
        let c = s
            .data
            .as_mut()
            .unwrap()
            .projects
            .first_mut()
            .unwrap()
            .coordinator
            .as_mut()
            .unwrap();
        if choose {
            c.presence = remote::Presence::Choose;
            c.candidates.push(docket_core::coordinator::link::Session {
                address: "t7".into(),
                name: "docket".into(),
                program: "pi".into(),
                created_ms: Some(0),
                labelled: true,
            });
        } else {
            c.presence = remote::Presence::Ended {
                ended: docket_core::coordinator::link::Ended {
                    address: "t7".into(),
                    exit: 0,
                    when: 0,
                },
            };
        }
    }

    pub(crate) fn studio_elapsed(&mut self, seconds: u64, offline: bool) {
        self.routes.first_mut().unwrap().name = "desktop".into();
        self.selected = Some("desktop".into());
        let s = self.session_mut().unwrap();
        let then = SystemTime::UNIX_EPOCH;
        s.strip_clock = Some(then.checked_add(Duration::from_secs(seconds)).unwrap());
        s.received = Some(then);
        for time in s.ages.values_mut() {
            *time = then;
        }
        if offline {
            s.state = State::Offline;
            s.lost = Some(then);
        }
    }

    pub(crate) fn studio(&mut self, repo: &docket_core::Repository, builds: &[String], page: &str) {
        self.selected = Some("work_mac".into());
        self.fixture("ready", vec![]);
        self.coordinator_fixture(
            remote::Presence::Live {
                address: "t42".into(),
            },
            None,
        );
        self.routes.first_mut().unwrap().name = "studio_mac".into();
        self.selected = Some("studio_mac".into());
        let s = self.session_mut().unwrap();
        let data = s.data.as_mut().unwrap();
        let p = data.projects.first_mut().unwrap();
        let mut other = p.clone();
        other.name = "timetable".into();
        other.key = "project-b".into();
        other.coordinator = None;
        other.sections.pulls = Section::new(Ok(vec![]));
        other.sections.tickets = Some(Section::new(Ok(vec![])));
        let live = docket_core::herdr::building_ids(builds);
        let mut limits = docket_core::capacity::Limits::default();
        limits.global = Some(10);
        p.name = "docket".into();
        let mut work = remote::work(repo, &[], Some(&live));
        let waits = limits
            .capacity(repo.prefix(), repo.repo_limit, Some(builds))
            .slot_waits(repo, |ticket| !live.contains(&ticket.id));
        for row in &mut work {
            if waits.contains_key(&row.id) {
                row.ledger = Some(remote::Ledger::InHand("Waiting for a slot".into(), None));
            }
        }
        p.sections.go = Section::new(Ok(work));
        p.sections.approvals = Some(
            repo.remote_approvals(Some(&live), Some(builds), Some(&limits))
                .unwrap(),
        );
        let mut tickets = remote::tickets(repo, Some(&live));
        for row in tickets.rows.iter_mut().flatten() {
            row.effective_idle_days = Some(if row.id == "docket-dnc.42.21" {
                41
            } else {
                row.age_days.min(4)
            });
        }
        p.sections.tickets = Some(tickets);
        s.prefs.page.project = Some(p.key.clone());
        s.prefs.page.tab = match page {
            "questions" => super::Tab::Questions,
            "steps" => super::Tab::Steps,
            "pulls" => super::Tab::Pulls,
            _ => super::Tab::Go,
        };
        s.prefs.page.tickets.view = match page {
            "board" => Some(super::Finder::Home),
            "list" | "reader" => Some(super::Finder::List),
            "graph" => Some(super::Finder::Graph),
            "backlog" => Some(super::Finder::Backlog),
            _ => None,
        };
        data.projects.push(other);
    }
}
#[test]
fn saved_board_visits_open_home_in_both_history_directions() {
    let mut prefs: super::Preferences = serde_json::from_str(
        r#"{
        "pins": [],
        "page": {"project": "north", "tab": "Questions", "tickets": {"view": "List"}},
        "back": [{"project": "north", "tab": "Questions", "tickets": {"view": "Board"}}],
        "forward": [{"project": null, "tab": "Questions", "tickets": {"view": "Board"}}]
    }"#,
    )
    .unwrap();
    assert!(prefs.go(true));
    assert_eq!(prefs.page.tickets.active(), Some(super::Finder::Home));
    assert_eq!(prefs.page.project.as_deref(), Some("north"));
    assert!(prefs.go(false));
    assert!(prefs.go(false));
    assert_eq!(prefs.page.tickets.active(), Some(super::Finder::Home));
    assert!(prefs.page.project.is_none());
    let saved = serde_json::to_string(&prefs).unwrap();
    assert!(saved.contains("Home"));
    assert!(!saved.contains("Board"));
}

impl super::Shell {
    pub(crate) fn status_followup_far_fixture(
        &mut self,
        repo: &docket_core::Repository,
        page: &str,
    ) {
        let stalled = self.stalled(repo);
        let builds = self.builds.as_deref().unwrap();
        self.machines.studio(repo, builds, page);
        let session = self.machines.session_mut().unwrap();
        let project = &mut session.data.as_mut().unwrap().projects[0];
        project.name = "Atlas".into();
        project.sections.pulls = Section::new(Ok(vec![]));
        if let Some(approvals) = &mut project.sections.approvals {
            approvals.ready.clear();
            approvals.proposals.clear();
        }
        let work = project.sections.go.rows.as_mut().unwrap();
        work.retain(|row| row.approved_by.is_some());
        for row in work {
            if let Some(entry) = stalled.iter().find(|entry| entry.id == row.id) {
                row.ledger = Some(remote::Ledger::Stuck(entry.why.clone()));
            }
        }
    }

    pub(crate) fn studio_receipt(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(target) = self.machines.work_control("ready") else {
            panic!("requires studio snapshot");
        };
        let ids = (17..=20).map(|n| format!("docket-dnc.38.{n}")).collect();
        target.send(
            self,
            "batch_go",
            remote::Args::Batch {
                scope: "ready".into(),
                ids,
            },
            cx,
        );
        self.machines.confirm_work();
    }
}
impl Machines {
    pub(crate) fn confirm_work(&mut self) {
        let key = self.current().unwrap().clone();
        let d = self.answers.rows.last_mut().unwrap();
        d.disconnect();
        let id = d.request.as_ref().unwrap().id.clone();
        let s = self.session_mut().unwrap();
        let mut data = s.data.clone().unwrap();
        let version = "post-version".to_owned();
        data.projects
            .first_mut()
            .unwrap()
            .sections
            .approvals
            .as_mut()
            .unwrap()
            .version = version.clone();
        data.receipts.push(remote::Receipt {
            v: 1,
            id,
            store: data.store.clone(),
            outcome: remote::Outcome::Confirmed {
                version,
                at: remote::now(),
                address: None,
                notice: remote::Notice::None,
            },
        });
        s.install(data);
        assert!(self.reconcile(&key).is_empty());
    }
    pub(crate) fn chat_cards(
        &mut self,
        repo: &docket_core::Repository,
        mut question: Question,
        mut step: docket_core::steps::OwnerStep,
    ) {
        self.limit_fixture(repo);
        let s = self.session_mut().unwrap();
        let project = s.data.as_mut().unwrap().projects.first_mut().unwrap();
        let id = "test-1.1";
        question.header.ticket = Some(id.into());
        step.ticket = Some(id.into());
        let sections = &mut project.sections;
        sections.questions = Section::new(Ok(vec![remote::Card::new(question).unwrap()]));
        sections.step_versions = Some(std::collections::BTreeMap::from([(
            step.id.clone(),
            remote::step_version(&step).unwrap(),
        )]));
        sections.steps = Section::new(Ok(vec![step]));
        let pull = sections.pulls.rows.as_mut().unwrap().first_mut().unwrap();
        pull.details.issue_ticket = Some(id.into());
        project.coordinator = Some(remote::Coordinator {
            version: "sessions".into(),
            group: "alpha".into(),
            launch_enabled: true,
            presence: remote::Presence::Missing,
            chat: None,
            issue_chats: Some(std::collections::BTreeMap::from([(
                id.into(),
                docket_core::issue_chat::Chat {
                    address: "t9".into(),
                    idle: true,
                },
            )])),
            covered: None,
            warning: None,
            candidates: vec![],
        });
    }
    pub(crate) fn limit_fixture(&mut self, repo: &docket_core::Repository) {
        self.fixture("connected", vec![]);
        let s = self.session_mut().unwrap();
        let mut data = snapshot(vec![]);
        let project = data.projects.first_mut().unwrap();
        let mut limits = docket_core::capacity::Limits::default();
        limits.global = Some(10);
        let mut approvals = repo
            .remote_approvals(
                Some(&std::collections::BTreeSet::new()),
                Some(&[]),
                Some(&limits),
            )
            .unwrap();
        approvals.global = Some(remote::Limit {
            value: Some(10),
            version: "global-token".into(),
        });
        project.sections.go = Section::new(Ok(remote::work(repo, &[], approvals.live.as_ref())));
        project.sections.tickets = Some(remote::tickets(repo, approvals.live.as_ref()));
        project.sections.approvals = Some(approvals);
        s.prefs.page.project = Some(project.key.clone());
        data.allocation_version = Some(1);
        s.install(data);
        s.allocation = Some(docket_core::slots::reading::Allocation {
            total: 10,
            projects: ["atlas", "relay"].map(str::to_owned).into(),
            usage: Some(docket_core::slots::reading::Usage {
                running: 3,
                granted: 1,
                waiting: 1,
                lent: 0,
            }),
        });
    }
    pub(crate) fn ticket_fixture(&mut self, repo: &docket_core::Repository, failed: bool) {
        self.fixture("connected", vec![]);
        let session = self.session_mut().unwrap();
        let mut data = snapshot(vec![]);
        let mut tickets = remote::tickets(repo, None);
        let rows = tickets.rows.as_mut().unwrap();
        let row = rows.first_mut().unwrap();
        row.documents = Some(vec![remote::Document {
            name: "brief.md".into(),
            version: Some("v1".into()),
        }]);
        row.body = "Keep the selected paragraph in view when the reader returns from another project. A release note can span several screens, so jumping back to the beginning makes it hard to compare two releases.\n\nRemember the nearest heading as well as the scroll offset. If someone rewrites the note while it is open, start at the heading rather than a position in the middle of an unrelated paragraph.\n\nCheck the following cases before closing this ticket:\n• Switch from alpha to beta and return with Back.\n• Resize the reader until the title wraps onto another line.\n• Remove the saved heading and open the document again.\n\nWhen the heading is gone, keep the document open and explain why the position could not be restored. Do not discard the reading position for the other project.\n\nRepeat the check with two documents that share the same name. Moving between them should not transfer the scroll position or the selected heading.\n\nFor the final check, reopen the archived report and follow its link to the current release. Use Back twice and confirm that both documents still open on the paragraphs you left.\n\nRecord the result for each window width and note any unexpected jump in the first line of visible text.".into();
        let project = data.projects.first_mut().unwrap();
        project.sections.tickets = Some(examples(
            row,
            "test",
            [
                "Restore the reading position when switching between projects with long release notes",
                "Keep headings visible while scrolling through a report",
                "Link the table of contents to the new heading anchors",
                "Remember the reader width between visits",
            ],
        ));
        let mut beta = project.clone();
        beta.name = "beta".into();
        beta.key = "project-b".into();
        beta.sections.tickets = Some(examples(
            row,
            "docs",
            [
                "Show the publication date next to each release",
                "Index archived release notes for full text search",
                "Restore search results after closing an archived document",
                "Remove duplicate links in the project index",
            ],
        ));
        beta.sections.pulls = Section::new(Ok(vec![]));
        data.projects.push(beta);
        session.install(data.clone());
        let key = ("project-a".to_owned(), "Tickets");
        let earlier = SystemTime::now()
            .checked_sub(Duration::from_secs(90))
            .unwrap();
        if failed {
            session.ages.insert(key.clone(), earlier);
            data.projects.first_mut().unwrap().sections.tickets =
                Some(Section::new(Err("Read timed out")));
            session.install(data);
            assert_eq!(session.ages.get(&key), Some(&earlier));
        }
        session.prefs.page.tab = super::Tab::Pulls;
        session.prefs.toggle_pin("project-a");
    }
}

#[test]
fn unsupported_or_offline_never_means_an_empty_ticket_read() {
    let old = snapshot(vec![]);
    let legacy = serde_json::to_string(&old).unwrap();
    assert!(!legacy.contains("\"tickets\""));
    let result = super::transport::ticket_snapshot(serde_json::from_str(&legacy).unwrap());
    assert_eq!(result.unwrap_err(), Problem::Old);
    let mut current = old;
    current.projects.first_mut().unwrap().sections.tickets = Some(Section::new(Ok(vec![])));
    let mut session = super::Session::new(super::Preferences::default());
    assert!(session.apply(Event::Refresh, None));
    session.finish(
        session.generation,
        super::transport::ticket_snapshot(current.clone()),
    );
    let received = session.received;
    assert!(received.is_some());
    assert!(session.apply(Event::Refresh, None));
    session.finish(session.generation, Err(Problem::Lost));
    assert_eq!(session.state, State::Offline);
    assert_eq!(received, session.received);
    let rows = |s: &super::Session| {
        s.data
            .as_ref()
            .unwrap()
            .projects
            .first()
            .unwrap()
            .sections
            .tickets
            .as_ref()
            .unwrap()
            .rows
            .is_some()
    };
    assert!(rows(&session));
    current.projects.first_mut().unwrap().sections.tickets = Some(Section::new(Err("Unavailable")));
    session.install(current.clone());
    assert!(rows(&session));
    current.store = "b".repeat(32);
    session.install(current);
    assert!(!rows(&session));
}

#[test]
fn unconfirmed_snapshot_waits_for_the_next_poll_without_installing() {
    let mut machines = Machines {
        selected: Some("work_mac".into()),
        ..Default::default()
    };
    let route = route("core");
    let (_, generation) = machines.observe(Some(vec![route.clone()])).pop().unwrap();
    assert!(machines.observe(Some(vec![route.clone()])).is_empty());
    let session = machines.session_mut().unwrap();
    session.finish(generation, Err(Problem::Lost));
    assert_eq!(session.state, State::Offline);
    assert!(session.data.is_none());
    assert!(machines.observe(Some(vec![route.clone()])).is_empty());
    machines.session_mut().unwrap().next = Instant::now();
    assert_eq!(machines.observe(Some(vec![route])).len(), 1);
}

#[test]
fn ticket_history_stays_with_the_core_and_session() {
    let mut machines = Machines {
        selected: Some("work_mac".into()),
        ..Default::default()
    };
    let original = route("core");
    machines.observe(Some(vec![original.clone()]));
    let prefs = &mut machines.session_mut().unwrap().prefs;
    prefs.toggle_pin("alpha");
    prefs.page.tickets.search = "garden".into();
    let mut drawer = prefs.page.clone();
    drawer.tickets.selection = Some(super::Selection {
        project: "alpha".into(),
        ticket: "app-1".into(),
        document: None,
    });
    assert!(prefs.visit(drawer.clone()));
    assert!(prefs.go(true));
    let mut replacement = original.clone();
    replacement.key.session = Some("other".into());
    machines.observe(Some(vec![replacement]));
    let other = &mut machines.session_mut().unwrap().prefs;
    assert!(other.page.tickets.search.is_empty() && other.pins.is_empty());
    assert!(!other.go(false) && !other.go(true));
    other.page.tickets.search = "shared title".into();
    machines.selected = None;
    assert!(machines.session().is_none());
    machines.selected = Some("work_mac".into());
    machines.observe(Some(vec![original]));
    let restored = &mut machines.session_mut().unwrap().prefs;
    assert!(restored.pins.contains("alpha"));
    assert_eq!(restored.page.tickets.search, "garden");
    let stored = serde_json::to_string(restored).unwrap();
    assert!(!stored.contains("garden"));
    let mut reopened: super::Preferences = serde_json::from_str(&stored).unwrap();
    assert!(reopened.pins.contains("alpha") && reopened.go(false));
    assert_eq!(reopened.page.tickets.selection.unwrap().project, "alpha");
    assert!(restored.go(false) && restored.page == drawer);
    assert!(restored.go(true));
    assert!(restored.visit(super::Page::default()));
    assert!(!restored.go(false));
}

#[test]
fn changed_review_can_catch_up_but_uncertain_delivery_cannot() {
    let mut track = super::outcomes::Track::default();
    let mut data = snapshot(vec![]);
    let mut alerts = vec![];
    let mut alert = |row: &remote::PullOutcome| alerts.push(row.url.clone());
    assert!(track.observe(&data, &mut alert).is_empty());
    let url = "https://github.com/demo/alpha/pull/42";
    data.projects.first_mut().unwrap().sections.outcomes =
        Some(Section::new(Ok(vec![remote::PullOutcome {
            url: url.into(),
            op: "closed".into(),
            closed_at: jiff::Timestamp::now().as_second(),
            version: Some("review".into()),
        }])));
    let first = track.observe(&data, &mut alert).pop().unwrap();
    assert!(track.observe(&data, &mut alert).is_empty());
    let receipt = |id, outcome| remote::Receipt {
        v: 1,
        store: data.store.clone(),
        id,
        outcome,
    };
    track.finish(&receipt(
        first.id,
        remote::Outcome::Changed {
            reason: "route".into(),
        },
    ));
    let second = track.observe(&data, &mut alert).pop().unwrap();
    data.receipts.push(receipt(
        second.id,
        remote::Outcome::Confirmed {
            address: Some("t9".into()),
            at: remote::now(),
            version: second.version,
            notice: remote::Notice::Unknown,
        },
    ));
    assert!(track.observe(&data, &mut alert).is_empty());
    assert!(track.lookup().next().is_none());
    assert_eq!(alerts, [url]);
}

#[test]
fn reconnect_baselines_even_the_outcomes_that_arrived_while_away() {
    let mut s = super::Session::new(super::Preferences::default());
    let mut data = snapshot(vec![]);
    let poll = |s: &mut super::Session, d: &Overview| {
        assert!(s.apply(Event::Refresh, None));
        s.finish(s.generation, Ok(d.clone()));
        s.outcomes.observe(s.data.as_ref().unwrap(), |_| {})
    };
    let outcome = |n| remote::PullOutcome {
        url: format!("https://github.com/demo/alpha/pull/{n}"),
        op: "merged".into(),
        closed_at: jiff::Timestamp::now().as_second() + n,
        version: Some("reviewed".into()),
    };
    let add = |data: &mut Overview, n| {
        data.projects
            .first_mut()
            .unwrap()
            .sections
            .outcomes
            .as_mut()
            .unwrap()
            .rows
            .as_mut()
            .unwrap()
            .push(outcome(n));
    };
    add(&mut data, 1);
    assert!(poll(&mut s, &data).is_empty());
    add(&mut data, 2);
    let requests = poll(&mut s, &data);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests.first().unwrap().target, outcome(2).url);
    assert!(poll(&mut s, &data).is_empty());
    s.apply(Event::Lost, None);
    add(&mut data, 3);
    assert!(poll(&mut s, &data).is_empty());
    assert!(poll(&mut s, &data).is_empty());
    add(&mut data, 4);
    assert_eq!(poll(&mut s, &data).len(), 1);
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

impl Machines {
    /// Show the far tab's revision line for a peer with the given revisions.
    pub(crate) fn revision_fixture(
        &mut self,
        name: &str,
        here: Option<&str>,
        peer: Option<&remote::PeerRevision>,
        lost: bool,
        details: bool,
        age: Duration,
    ) {
        self.routes.first_mut().unwrap().name = name.into();
        self.selected = Some(name.into());
        let s = self.session_mut().unwrap();
        s.revision.fixture(here, peer, lost, details, age);
    }
}
