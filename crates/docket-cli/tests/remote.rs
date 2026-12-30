#[cfg(unix)]
mod executable;
mod fixtures;
mod support;
#[cfg(test)]
mod tests {
    use super::support;
    use docket_core::remote::{
        self, Args, Card, Config, Lookup, Notice, Outcome, Overview, Receipt, Request,
    };
    use std::{
        fs::{self, File},
        io::Write,
        path::Path,
        process::{Command, Stdio},
    };

    fn docket(root: &Path) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_docket"));
        cmd.env_clear()
            .envs(support::sandbox(root))
            .env(
                "PATH",
                std::env::join_paths([root, Path::new("/usr/bin"), Path::new("/bin")]).unwrap(),
            )
            .env("HOME", root)
            .env("XDG_DATA_HOME", root)
            .current_dir(root);
        cmd
    }
    fn run(root: &Path, verb: &str, input: &[u8]) -> Vec<u8> {
        let mut child = docket(root)
            .args(["remote", verb])
            .args((verb == "act").then_some("--owner"))
            .arg("--json")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        output.stdout
    }
    fn read(root: &Path, lookup: &[String]) -> Overview {
        let bytes = serde_json::to_vec(&Lookup {
            v: 1,
            read: "overview",
            lookup,
        })
        .unwrap();
        serde_json::from_slice(&run(root, "snapshot", &bytes)).unwrap()
    }
    fn act(root: &Path, r: &Request) -> Receipt {
        serde_json::from_slice(&run(root, "act", &serde_json::to_vec(r).unwrap())).unwrap()
    }
    fn card(data: &Overview) -> &Card {
        data.projects
            .first()
            .unwrap()
            .sections
            .questions
            .rows
            .as_ref()
            .unwrap()
            .first()
            .unwrap()
    }
    fn crash_after_publication(root: &Path, req: &Request) {
        // Restore the exact durable reservation left before notification and completion.
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Reservation {
            digest: String,
            outcome: Outcome,
            proof: Proof,
        }
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Proof {
            project: String,
            target: String,
            version: String,
            at: String,
            message: String,
        }
        let path = root
            .join("docket/remote")
            .join(format!("{}-{}.json", req.store, req.id));
        let mut row: Reservation = serde_json::from_reader(File::open(&path).unwrap()).unwrap();
        row.outcome = Outcome::Pending;
        remote::save_private(&path, &row).unwrap();
        let Outcome::Duplicate { original } = act(root, req).outcome else {
            panic!("expected a duplicate")
        };
        assert!(
            matches!(original.outcome,Outcome::Confirmed{version,notice:Notice::Unknown,..} if version==row.proof.version)
        );
        assert_eq!(card(&read(root, &[])).question.history.len(), 1);
    }
    fn step_actions(root: &Path) {
        for (op, args) in [
            (
                "step_done",
                Args::Result {
                    result: "It worked".into(),
                },
            ),
            (
                "step_cannot_do",
                Args::Reason {
                    reason: "No access".into(),
                },
            ),
            ("step_done", Args::Empty {}),
        ] {
            let data = read(root, &[]);
            let p = data.projects.first().unwrap();
            let step = p
                .sections
                .steps
                .rows
                .as_ref()
                .unwrap()
                .iter()
                .find(|s| s.state == docket_core::steps::State::Open)
                .unwrap();
            let req = Request {
                v: 1,
                store: data.store.clone(),
                id: remote::random_id().unwrap(),
                project: p.key.clone(),
                target: step.id.clone(),
                version: p
                    .sections
                    .step_versions
                    .as_ref()
                    .unwrap()
                    .get(&step.id)
                    .unwrap()
                    .clone(),
                op: op.into(),
                args,
            };
            let create_next = !matches!(req.args, Args::Empty {});
            verify_step_action(root, req);
            if create_next {
                assert!(
                    docket(root)
                        .current_dir(&p.key)
                        .env("HC_TERMINAL_ID", "t42")
                        .args(["step", "create", "Test access", "--then", "Continue"])
                        .status()
                        .unwrap()
                        .success()
                );
            }
        }
    }
    fn verify_step_action(root: &Path, mut req: Request) {
        interrupted_step(root, &req);
        req.id = remote::random_id().unwrap();
        let retired: Receipt = serde_json::from_slice(&run(
            root,
            "retire",
            &serde_json::to_vec(&req.key()).unwrap(),
        ))
        .unwrap();
        assert!(matches!(retired.outcome, Outcome::Changed { .. }));
        assert_eq!(
            act(root, &req).outcome,
            Outcome::Duplicate {
                original: Box::new(retired)
            }
        );
        if req.op == "step_cannot_do" {
            let blank = Request {
                id: remote::random_id().unwrap(),
                args: Args::Reason { reason: " ".into() },
                ..req.clone()
            };
            assert!(matches!(act(root, &blank).outcome, Outcome::Refused { .. }));
        }
        req.id = remote::random_id().unwrap();
        let hold = Path::new(&req.project).join(".git/docket/hold/app-1");
        let prior_hold = hold.exists().then(|| fs::read(&hold).unwrap());
        let step_path = Path::new(&req.project)
            .join(".git/docket/steps")
            .join(format!("{}.json", req.target));
        let prior_step = step_path.exists().then(|| fs::read(&step_path).unwrap());
        let reply = act(root, &req);
        let Outcome::Confirmed { version, .. } = &reply.outcome else {
            panic!("{reply:?}")
        };
        assert_eq!(
            act(root, &req).outcome,
            Outcome::Duplicate {
                original: Box::new(reply.clone())
            }
        );
        let after = read(root, std::slice::from_ref(&req.id));
        assert_eq!(after.receipts.first(), Some(&reply));
        let sections = &after.projects.first().unwrap().sections;
        let saved = sections
            .steps
            .rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|s| s.id == req.target)
            .unwrap();
        assert_eq!(
            sections.step_versions.as_ref().unwrap().get(&saved.id),
            Some(version)
        );
        assert_eq!(saved.remote_id.as_ref(), Some(&req.id));
        match &req.args {
            Args::Result { result } => assert_eq!(saved.result.as_ref(), Some(result)),
            Args::Reason { reason } => assert_eq!(saved.reason.as_ref(), Some(reason)),
            Args::Empty {} => assert!(saved.result.is_none()),
            Args::ApprovePull(_)
            | Args::Batch { .. }
            | Args::OutcomeUrl { .. }
            | Args::Ready { .. }
            | Args::Undo { .. }
            | Args::Limit { .. }
            | Args::Pull { .. }
            | Args::Address { .. }
            | Args::Write { .. }
            | Args::Accept { .. }
            | Args::Pick { .. } => {
                panic!("not a step")
            }
        }
        assert!(
            sections
                .go
                .rows
                .as_ref()
                .unwrap()
                .iter()
                .all(|w| w.hold.is_none())
        );
        assert!(!hold.exists());
        recover_step(root, &req, version, &hold, prior_hold, prior_step);
        req.args = Args::Result {
            result: "Changed".into(),
        };
        assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
        req.id = remote::random_id().unwrap();
        if req.op == "step_cannot_do" {
            req.args = Args::Reason {
                reason: "Changed".into(),
            };
        }
        assert!(matches!(act(root, &req).outcome, Outcome::Changed { .. }));
    }
    fn recover_step(
        root: &Path,
        req: &Request,
        version: &str,
        hold: &Path,
        prior: Option<Vec<u8>>,
        prior_step: Option<Vec<u8>>,
    ) {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Reservation {
            digest: String,
            outcome: Outcome,
            proof: StepProof,
        }
        #[derive(serde::Serialize, serde::Deserialize)]
        struct StepProof {
            step: bool,
            project: String,
            target: String,
            at: String,
            version: String,
            message: Option<String>,
        }
        let path = root
            .join("docket/remote")
            .join(format!("{}-{}.json", req.store, req.id));
        let mut row: Reservation = serde_json::from_reader(File::open(&path).unwrap()).unwrap();
        row.outcome = Outcome::Pending;
        remote::save_private(&path, &row).unwrap();
        let lookup = || {
            read(root, std::slice::from_ref(&req.id))
                .receipts
                .remove(0)
                .outcome
        };
        // Restore the exact pre-publication state with a valid request and proof.
        let step_path = Path::new(&req.project)
            .join(".git/docket/steps")
            .join(format!("{}.json", req.target));
        let published = fs::read(&step_path).unwrap();
        fs::remove_file(&step_path).unwrap();
        if let Some(bytes) = prior_step {
            File::create_new(&step_path)
                .unwrap()
                .write_all(&bytes)
                .unwrap();
        }
        if let Some(bytes) = prior {
            File::create_new(hold).unwrap().write_all(&bytes).unwrap();
        }
        assert_eq!(lookup(), Outcome::Pending);
        let Outcome::Duplicate { original } = act(root, req).outcome else {
            panic!("expected reserved request")
        };
        assert_eq!(original.outcome, Outcome::Pending);
        if step_path.exists() {
            fs::remove_file(&step_path).unwrap();
        }
        File::create_new(&step_path)
            .unwrap()
            .write_all(&published)
            .unwrap();
        if hold.exists() {
            assert_eq!(lookup(), Outcome::Pending);
            fs::remove_file(hold).unwrap();
        }
        let Outcome::Confirmed {
            version: published,
            notice: Notice::Unknown,
            ..
        } = lookup()
        else {
            panic!("expected a recovered step")
        };
        assert_eq!(published, version);
    }
    fn interrupted_step(root: &Path, req: &Request) {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Reservation {
            digest: String,
            outcome: Outcome,
            proof: Option<()>,
        }
        // Restore a real reservation without its proof, as if stopped before publication.
        let mut stale = req.clone();
        stale.version.push('0');
        assert!(matches!(act(root, &stale).outcome, Outcome::Changed { .. }));
        let path = root
            .join("docket/remote")
            .join(format!("{}-{}.json", req.store, req.id));
        let mut row: Reservation = serde_json::from_reader(File::open(&path).unwrap()).unwrap();
        row.outcome = Outcome::Pending;
        remote::save_private(&path, &row).unwrap();
        let Outcome::Duplicate { original } = act(root, &stale).outcome else {
            panic!("expected duplicate")
        };
        assert_eq!(original.outcome, Outcome::Pending);
        assert_eq!(
            read(root, std::slice::from_ref(&req.id)).receipts.first(),
            Some(original.as_ref())
        );
    }
    fn actions(root: &Path) {
        let data = read(root, &[]);
        let q = card(&data);
        let mut req = Request {
            v: 1,
            store: data.store.clone(),
            id: remote::random_id().unwrap(),
            project: data.projects.first().unwrap().key.clone(),
            target: q.question.header.id.clone(),
            version: q.version.clone(),
            op: "answer".into(),
            args: Args::Write {
                write: "Blue".into(),
            },
        };
        let reply = act(root, &req);
        let Outcome::Confirmed {
            version,
            notice: Notice::Failed,
            ..
        } = &reply.outcome
        else {
            panic!("{reply:?}")
        };
        assert_eq!(
            act(root, &req).outcome,
            Outcome::Duplicate {
                original: Box::new(reply.clone())
            }
        );
        assert_eq!(
            read(root, std::slice::from_ref(&req.id)).receipts.first(),
            Some(&reply)
        );
        crash_after_publication(root, &req);
        req.args = Args::Write {
            write: "Red".into(),
        };
        assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
        req.id = remote::random_id().unwrap();
        assert!(matches!(act(root, &req).outcome, Outcome::Changed { .. }));
        req.id = remote::random_id().unwrap();
        req.args = Args::Empty {};
        req.version.clone_from(version);
        req.op = "approve_pull".into();
        assert!(matches!(act(root, &req).outcome, Outcome::Refused { .. }));
        req.id = remote::random_id().unwrap();
        req.op = "reopen".into();
        assert_eq!(
            read(root, std::slice::from_ref(&req.id))
                .receipts
                .first()
                .unwrap()
                .outcome,
            Outcome::Absent
        );
        let retired: Receipt = serde_json::from_slice(&run(
            root,
            "retire",
            &serde_json::to_vec(&req.key()).unwrap(),
        ))
        .unwrap();
        assert_eq!(
            retired.outcome,
            Outcome::Changed {
                reason: "retired".into()
            }
        );
        assert_eq!(
            act(root, &req).outcome,
            Outcome::Duplicate {
                original: Box::new(retired)
            }
        );
        for verb in ["resend_notice", "reopen", "set_aside", "need_evidence"] {
            req.id = remote::random_id().unwrap();
            req.op = verb.into();
            let result = act(root, &req);
            let Outcome::Confirmed { version, .. } = result.outcome else {
                panic!("{result:?}")
            };
            req.version = version;
        }
        assert_eq!(card(&read(root, &[])).question.history.len(), 4);
    }
    #[cfg(unix)]
    mod coordinators;

    /// A clone of demo/alpha whose work branch is its default branch.
    fn cloned_alpha(checkout: &Path) {
        let init = ["init".into(), checkout.display().to_string()];
        for args in [
            &init.each_ref().map(String::as_str)[..],
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/demo/alpha.git",
            ],
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "--allow-empty",
                "-qm",
                "seed",
            ],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        ] {
            let mut git = Command::new("git");
            if args[0] != "init" {
                git.current_dir(checkout);
            }
            assert!(git.args(args).status().unwrap().success(), "{args:?}");
        }
    }

    #[test]
    fn far_pull_reads_only_the_selected_v1_store() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let checkout = root.join("demo");
        cloned_alpha(&checkout);
        fs::create_dir(root.join("docket")).unwrap();
        let gh = root.join("gh");
        let url = "https://github.com/demo/alpha/pull/7";
        let head = "a".repeat(40);
        let row = format!(
            r#"{{"number":7,"url":"{url}","headRefOid":"{head}","headRefName":"topic","baseRefName":"main","title":"Example","body":"![Preview](https://github.com/user-attachments/assets/abc)","isDraft":false,"approved":true,"mergeable":"MERGEABLE","statusCheckRollup":[{{"name":"test","conclusion":"SUCCESS"}}],"files":[{{"path":"demo.rs","additions":1,"deletions":0}}]}}"#
        );
        let fixture_file =
            |path: &Path, text: String| File::create(path).unwrap().write_all(text.as_bytes());
        crate::executable::install(
            &gh,
            &format!(
                "#!/bin/sh\nif [ \"$1\" = api ]; then printf 'abcd'; exit; fi\n[ \"$1 $2\" = 'pr list' ] || exit 1\necho '[{row}]'\n"
            ),
            0o755,
        );
        let legacy = root.join("docket/pulls/demo/alpha/7");
        fs::create_dir_all(&legacy).unwrap();
        fixture_file(&legacy.join(format!("{head}.json")), format!(r#"{{"pull":"{url}","head":"{head}","kind":"confirm","status":"answered","answer":"accept","evidence":["{url}"],"by":"owner","source":"window","approved":true,"at":"2026-12-14T15:00:03Z"}}"#)).unwrap();
        let approved = || {
            read(root, &[])
                .projects
                .first()
                .unwrap()
                .sections
                .pulls
                .rows
                .as_ref()
                .unwrap()
                .first()
                .unwrap()
                .approval()
        };
        for (kind, base) in [("repos", checkout.join(".git")), ("watch", root.to_owned())] {
            fixture_file(
                &root.join("docket/config.toml"),
                format!("{kind} = [{checkout:?}]\n"),
            )
            .unwrap();
            let data: Overview =
                serde_json::from_slice(&run(root, "snapshot", br#"{"v":1,"read":"tickets"}"#))
                    .unwrap();
            let project = data.projects.first().unwrap();
            assert_eq!(project.sections.tickets.is_some(), kind == "repos");
            assert_eq!(approved(), Some(false));
            let dir = base.join("docket/approvals/demo/alpha/7");
            fs::create_dir_all(&dir).unwrap();
            let fixture = |oid: &str, source: &str| {
                let data = format!(
                    r#"{{"version":1,"pull":"{url}","head":"{oid}","by":"owner","source":"{source}","at":"2026-12-14T15:00:03Z"}}"#
                );
                fixture_file(&dir.join(format!("{oid}.json")), data).unwrap();
            };
            fixture(&"b".repeat(40), "window");
            assert_eq!(approved(), Some(false));
            fixture(&head, "other");
            assert_eq!(approved(), None);
            fixture(&head, "window");
            assert_eq!(approved(), Some(true));
            check_detail(root);
        }
        check_send_back(root);
    }

    fn check_send_back(root: &Path) {
        let gh = root.join("gh");
        let listing = fs::read_to_string(&gh).unwrap();
        crate::executable::install(
            &gh,
            &listing.replace("SUCCESS", "FAILURE").replace(
                "\"name\":\"test\"",
                "\"status\":\"COMPLETED\",\"name\":\"test\"",
            ),
            0o755,
        );
        let request = |op: &str| {
            let data = read(root, &[]);
            let project = data.projects.first().unwrap();
            let p = project
                .sections
                .pulls
                .rows
                .as_ref()
                .unwrap()
                .first()
                .unwrap();
            Request {
                v: 1,
                store: data.store,
                project: project.key.clone(),
                target: p.url.clone(),
                id: remote::random_id().unwrap(),
                version: p.details.fix_version.clone().unwrap(),
                op: op.into(),
                args: Args::Pull {
                    url: p.url.clone(),
                    head: p.oid.clone(),
                },
            }
        };
        let req = request("send_back");
        let mut changed = req.clone();
        changed.id = remote::random_id().unwrap();
        changed.version = "old".into();
        assert!(matches!(
            act(root, &changed).outcome,
            Outcome::Changed { .. }
        ));
        let mut moved = req.clone();
        moved.id = remote::random_id().unwrap();
        moved.args = Args::Pull {
            url: moved.target.clone(),
            head: "c".repeat(40),
        };
        assert!(matches!(act(root, &moved).outcome, Outcome::Changed { .. }));
        let mut wrong = req.clone();
        wrong.id = remote::random_id().unwrap();
        wrong.op = "approve_pull".into();
        assert!(matches!(act(root, &wrong).outcome, Outcome::Refused { .. }));
        let receipt = act(root, &req);
        assert!(matches!(
            &receipt.outcome,
            Outcome::Confirmed {
                notice: Notice::None, version,
                ..
            } if version == &request("retry_send_back").version
        ));
        assert_eq!(
            act(root, &req).outcome,
            Outcome::Duplicate {
                original: Box::new(receipt)
            }
        );
        assert!(matches!(
            act(root, &request("send_back")).outcome,
            Outcome::Refused { .. }
        ));
        assert!(matches!(
            act(root, &request("retry_send_back")).outcome,
            Outcome::Confirmed { .. }
        ));
    }

    fn check_detail(root: &Path) {
        let overview = read(root, &[]);
        let project = overview.projects.first().unwrap();
        let p = project
            .sections
            .pulls
            .rows
            .as_ref()
            .unwrap()
            .first()
            .unwrap();
        assert_eq!(p.details.mergeable.as_deref(), Some("MERGEABLE"));
        assert_eq!(
            p.details.files.as_ref().unwrap().first().unwrap().path,
            "demo.rs"
        );
        assert_eq!(
            p.details
                .checks
                .as_ref()
                .unwrap()
                .first()
                .unwrap()
                .conclusion
                .as_deref(),
            Some("SUCCESS")
        );
        let image = "https://github.com/user-attachments/assets/abc";
        let version = p.details.image_version.as_ref().unwrap();
        let request = |url: &str, rev: &str| {
            let req = remote::ImageRequest {
                v: 1,
                read: "detail".into(),
                store: overview.store.clone(),
                project: project.key.clone(),
                target: p.url.clone(),
                version: rev.into(),
                image: url.into(),
            };
            let reply: remote::ImageReply =
                serde_json::from_slice(&run(root, "snapshot", &serde_json::to_vec(&req).unwrap()))
                    .unwrap();
            reply.detail.bytes
        };
        assert_eq!(request(image, version).as_deref(), Some("YWJjZA=="));
        assert!(request(image, "changed").is_none());
        assert!(request("https://github.com/user-attachments/assets/other", version).is_none());
        assert!(request("file:///tmp/image", version).is_none());
    }

    fn sample() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let checkout = root.join("sample project");
        assert!(
            Command::new("git")
                .arg("init")
                .arg(&checkout)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(root.join("docket")).unwrap();
        assert!(
            docket(root)
                .current_dir(&checkout)
                .args(["init", "--prefix", "app"])
                .status()
                .unwrap()
                .success()
        );
        let ticket = checkout.join("tickets/app-1.md");
        let bytes=b"---\nid: app-1\ntitle: Review this\ntype: task\nstatus: open\npriority: 2\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-14\nclosed: null\nclose_reason: null\n---\n";
        let bytes = [bytes.as_slice(), super::fixtures::proposal().as_bytes()].concat();
        File::create_new(&ticket)
            .unwrap()
            .write_all(&bytes)
            .unwrap();
        assert_eq!(
            run(root, "snapshot", br#"{"v":2}"#),
            br#"{"error":"unsupported","supported":[1]}"#
        );
        assert_eq!(read(root, &[]).config, Config::Missing);
        writeln!(
            File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{checkout:?}]"
        )
        .unwrap();
        tmp
    }

    #[test]
    fn home_has_its_own_versioned_read() {
        let tmp = sample();
        let root = tmp.path();
        let overview = read(root, &[]);
        assert_eq!(overview.home_version, Some(1));
        let page: remote::HomeSnapshot =
            serde_json::from_slice(&run(root, "snapshot", br#"{"v":1,"read":"home"}"#)).unwrap();
        assert_eq!(page.v, 1);
        assert_eq!(page.store, overview.store);
        assert_eq!(page.scope, "All projects");
        assert_eq!(page.work[0].project, "sample project");
    }

    #[test]
    fn triage_has_its_own_versioned_read() {
        let tmp = sample();
        let root = tmp.path();
        let overview = read(root, &[]);
        assert_eq!(overview.triage_version, Some(1));
        let triage: remote::TriageSnapshot =
            serde_json::from_slice(&run(root, "snapshot", br#"{"v":1,"read":"triage"}"#)).unwrap();
        assert_eq!(triage.store, overview.store);
        let page = triage.page.unwrap();
        assert_eq!(
            page.in_turn
                .iter()
                .map(|card| card.id.as_str())
                .collect::<Vec<_>>(),
            ["app-1"]
        );
        assert_eq!(
            (page.first.len(), page.paused.len(), page.unreadable.len()),
            (0, 0, 0)
        );
    }

    #[test]
    fn triage_reports_a_missing_checkout_without_erasing_readable_work() {
        let tmp = sample();
        let root = tmp.path();
        let harbor = root.join("sample project");
        let missing = root.join("unavailable");
        writeln!(
            File::create(root.join("docket/config.toml")).unwrap(),
            "repos = [{harbor:?}, {missing:?}]",
        )
        .unwrap();
        let triage: remote::TriageSnapshot =
            serde_json::from_slice(&run(root, "snapshot", br#"{"v":1,"read":"triage"}"#)).unwrap();
        let page = triage.page.unwrap();
        assert_eq!(page.unreadable, ["unavailable"]);
        assert_eq!(page.in_turn.first().unwrap().id, "app-1");
    }

    mod far_work;

    #[cfg(unix)]
    #[test]
    fn far_design_images_and_pick_are_bound_to_the_reviewed_proposal() {
        use docket_core::question::{Draft, Kind, Questions};
        let tmp = sample();
        let root = tmp.path();
        let checkout = root.join("sample project");
        assert!(
            Command::new("git")
                .current_dir(&checkout)
                .args([
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/demo/alpha.git"
                ])
                .status()
                .unwrap()
                .success()
        );
        crate::executable::install(
            &root.join("gh"),
            "#!/bin/sh\n[ \"$1\" = api ] || exit 1\nprintf abcd\n",
            0o755,
        );
        let store = Questions::open(&checkout).unwrap();
        let image = format!(
            "https://github.com/demo/alpha/blob/{}/app-1/Trend/peak.png?raw=true",
            "a".repeat(40)
        );
        let other = image.replace("peak.png", "bar.png");
        let options =
            format!(r#"{{"Peaks":{{"Trend":["{image}"]}},"Bars":{{"Trend":["{other}"]}}}}"#);
        let question = store
            .create_design(
                Draft {
                    ticket: Some("app-1".into()),
                    pull: None,
                    kind: Kind::Design,
                    title: "Forecast".into(),
                    ask: "Choose a chart for Trend.".into(),
                    recommendation: Some("Peaks".into()),
                    options: vec!["Peaks".into(), "Bars".into()],
                    evidence: vec![image.clone(), other],
                    asked_by: None,
                },
                serde_json::from_str(&options).unwrap(),
                None,
            )
            .unwrap();
        let data = read(root, &[]);
        let q = card(&data);
        let req = Request {
            v: 1,
            store: data.store.clone(),
            id: remote::random_id().unwrap(),
            project: data.projects.first().unwrap().key.clone(),
            target: question.header.id,
            version: q.version.clone(),
            op: "answer".into(),
            args: Args::Pick {
                pick: vec!["Peaks".into()],
            },
        };
        let fetch = |url: &str| {
            let detail = remote::ImageRequest {
                v: 1,
                read: "detail".into(),
                store: req.store.clone(),
                project: req.project.clone(),
                target: req.target.clone(),
                version: req.version.clone(),
                image: url.into(),
            };
            let reply: remote::ImageReply = serde_json::from_slice(&run(
                root,
                "snapshot",
                &serde_json::to_vec(&detail).unwrap(),
            ))
            .unwrap();
            reply.detail.bytes
        };
        assert_eq!(fetch(&image).as_deref(), Some("YWJjZA=="));
        assert!(fetch(&image.replace("peak.png", "unknown.png")).is_none());
        assert!(matches!(act(root, &req).outcome, Outcome::Confirmed { .. }));
        assert!(fetch(&image).is_none());
        let verdict = store.show_with_design(&req.target).unwrap().1.unwrap();
        assert_eq!(verdict.approved_option.as_deref(), Some("Peaks"));
    }

    #[cfg(unix)]
    #[test]
    fn far_step_image_requires_current_version_and_attached_file() {
        use docket_core::steps::{Context, Details, Extras, Steps};
        let tmp = sample();
        let root = tmp.path();
        let checkout = root.join("sample project");
        assert!(
            Command::new("git")
                .current_dir(&checkout)
                .args([
                    "remote",
                    "add",
                    "origin",
                    "https://github.com/demo/alpha.git"
                ])
                .status()
                .unwrap()
                .success()
        );
        crate::executable::install(
            &root.join("gh"),
            "#!/bin/sh\n[ \"$1\" = api ] || exit 1\nprintf abcd\n",
            0o755,
        );
        let image = format!(
            "https://github.com/demo/alpha/blob/{}/app-1/Trend/chart.png?raw=true",
            "a".repeat(40)
        );
        let store = Steps::open(&checkout).unwrap();
        store
            .create_with_details(
                Some("app-1"),
                "Compare the chart",
                "I’ll update the labels.",
                None,
                "t99",
                Extras {
                    details: Some(Details {
                        context: Context {
                            images: vec![image.clone()],
                            ..Context::default()
                        },
                        ..Details::default()
                    }),
                    evidence: Vec::new(),
                },
            )
            .unwrap();
        let data = read(root, &[]);
        let step = store.list().unwrap().pop().unwrap();
        let mut request = remote::ImageRequest {
            v: 1,
            read: "detail".into(),
            store: data.store,
            project: data.projects.first().unwrap().key.clone(),
            version: remote::step_version(&step).unwrap(),
            target: step.id,
            image,
        };
        let fetch = |req: &remote::ImageRequest| {
            let reply: remote::ImageReply =
                serde_json::from_slice(&run(root, "snapshot", &serde_json::to_vec(req).unwrap()))
                    .unwrap();
            reply.detail.bytes
        };
        assert_eq!(fetch(&request).as_deref(), Some("YWJjZA=="));
        let mut changed = request.clone();
        changed.image = changed.image.replace("chart.png", "other.png");
        assert!(fetch(&changed).is_none());
        request.version.push('0');
        assert!(fetch(&request).is_none());
    }

    #[test]
    fn far_defect_picture_reads_only_current_attachments_from_the_host() {
        use std::fmt::Write as _;
        let tmp = sample();
        let root = tmp.path();
        let checkout = root.join("sample project");
        let ticket = checkout.join("tickets/app-1.md");
        let reference = "builds/app-1/evidence/attached.png";
        let prose = "builds/app-1/evidence/mentioned.png";
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(&checkout)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
        };
        let put = |path, bytes: &[u8]| {
            File::create(checkout.join(path))
                .unwrap()
                .write_all(bytes)
                .unwrap();
        };
        put(
            "docket.toml",
            b"prefix = 'app'\ncode_repo = '.'\nwork_branch = 'main'\n",
        );
        put(".gitignore", b"builds/*/evidence/\n");
        git(&["add", "docket.toml", ".gitignore"]);
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "-qm",
            "Setup",
        ]);
        fs::create_dir_all(checkout.join("builds/app-1/evidence")).unwrap();
        let png = include_bytes!("../../docket-platform/icons/docket-16.png");
        for path in [reference, prose] {
            put(path, png);
        }
        let mut saved = docket_core::parse(&fs::read_to_string(&ticket).unwrap()).unwrap();
        writeln!(
            saved.body,
            "\n\n## Details\nPicture: {prose}\n\n## Pictures\n- {reference}"
        )
        .unwrap();
        put(
            "tickets/app-1.md",
            docket_core::print(&saved).unwrap().as_bytes(),
        );
        let data = read(root, &[]);
        let project = data.projects.first().unwrap();
        let work = project
            .sections
            .go
            .rows
            .as_ref()
            .unwrap()
            .iter()
            .find(|row| row.id == "app-1")
            .unwrap();
        let version = work
            .image_version
            .clone()
            .expect("the host versions attached pictures");
        let mut request = remote::ImageRequest {
            v: 1,
            read: "detail".into(),
            store: data.store,
            project: project.key.clone(),
            target: work.id.clone(),
            image: reference.into(),
            version,
        };
        let fetch = |req: &remote::ImageRequest| {
            let reply: remote::ImageReply =
                serde_json::from_slice(&run(root, "snapshot", &serde_json::to_vec(req).unwrap()))
                    .unwrap();
            reply.detail.bytes
        };
        assert!(
            fetch(&request).is_some_and(|encoded| encoded.starts_with("iVBORw0KGgo")),
            "the paired read must return PNG bytes"
        );
        request.image = prose.into();
        assert!(fetch(&request).is_none());
        request.image = reference.into();
        saved.body = saved.body.replace("## Pictures", "## Unattached");
        put(
            "tickets/app-1.md",
            docket_core::print(&saved).unwrap().as_bytes(),
        );
        assert!(fetch(&request).is_none());
    }

    #[test]
    fn overview_and_owner_actions() {
        let tmp = sample();
        let root = tmp.path();
        let checkout = root.join("sample project");
        let ticket = checkout.join("tickets/app-1.md");
        let bytes = fs::read(&ticket).unwrap();
        let reply = read(root, &[]);
        assert_eq!(reply.v, 1);
        assert_eq!(reply.config, Config::Ok);
        let project = reply.projects.first().unwrap();
        assert_eq!(project.name, "sample project");
        assert_eq!(project.sections.questions.rows, Some(vec![]));
        assert_eq!(
            project
                .sections
                .go
                .rows
                .as_ref()
                .unwrap()
                .first()
                .unwrap()
                .title,
            "Review this"
        );
        assert!(project.sections.pulls.error.is_some());
        far_ticket_reads(root, &checkout);
        assert_eq!(fs::read(ticket).unwrap(), bytes);
        assert!(
            docket(root)
                .current_dir(&checkout)
                .args([
                    "question",
                    "new",
                    "--ticket",
                    "app-1",
                    "--kind",
                    "text",
                    "--title",
                    "Colour",
                    "--ask",
                    "Which colour?"
                ])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            !docket(root)
                .args(["remote", "act", "--json"])
                .output()
                .unwrap()
                .status
                .success()
        );
        actions(root);
        seed_hold(root, &checkout);
        step_actions(root);
        // Signed far approval fails closed by default under Rule 1 deployment gate
        // and writes zero approval receipts.
        let approve_req = Request {
            v: 1,
            store: read(root, &[]).store,
            id: remote::random_id().unwrap(),
            project: checkout.to_string_lossy().into_owned(),
            target: "https://github.com/demo/app/pull/42".into(),
            version: "rev-1".into(),
            op: "approve_pull".into(),
            args: Args::Empty {},
        };
        let reply = act(root, &approve_req);
        assert!(matches!(reply.outcome, Outcome::Refused { .. }));
        assert!(!checkout.join(".git/docket/approvals").exists());
    }
    fn far_ticket_reads(root: &Path, checkout: &Path) {
        let dir = checkout.join("builds/app-1/evidence");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("result.txt");
        let mut output = File::create_new(&file).unwrap();
        output.write_all(b"First run").unwrap();
        let snapshot = run(root, "snapshot", br#"{"v":1,"read":"tickets"}"#);
        let data: Overview = serde_json::from_slice(&snapshot).unwrap();
        assert_eq!(data.ticket_version, Some(1));
        let project = data.projects.first().unwrap();
        let section = project.sections.tickets.as_ref().unwrap();
        let ticket = section.rows.as_ref().unwrap().first().unwrap();
        assert_eq!(ticket.title, "Review this");
        assert_eq!(ticket.status, "open");
        assert_eq!(
            ticket.age_days,
            docket_core::ages::days_ago(&ticket.today, &ticket.created).unwrap()
        );
        let document = ticket.documents.as_ref().unwrap().first().unwrap();
        assert_eq!(document.name, "evidence/result.txt");
        let mut request = remote::DocumentRequest {
            v: 1,
            read: "detail".into(),
            store: data.store,
            project: project.key.clone(),
            target: ticket.id.clone(),
            version: document.version.clone().unwrap(),
            document: document.name.clone(),
        };
        let read_detail = |input: &remote::DocumentRequest| -> remote::DocumentReply {
            serde_json::from_slice(&run(root, "snapshot", &serde_json::to_vec(input).unwrap()))
                .unwrap()
        };
        assert_eq!(
            read_detail(&request).detail.text.as_deref(),
            Some("First run")
        );
        let store = std::mem::replace(&mut request.store, "b".repeat(32));
        assert!(read_detail(&request).detail.error.is_some());
        request.store = store;
        let project = std::mem::replace(&mut request.project, "not configured".into());
        assert!(read_detail(&request).detail.error.is_some());
        request.project = project;
        let name = std::mem::replace(&mut request.document, "../../docket.toml".into());
        assert!(read_detail(&request).detail.error.is_some());
        request.document = name;
        output.write_all(b" changed").unwrap();
        let changed = read_detail(&request);
        assert!(changed.detail.text.is_none());
        assert!(changed.detail.error.unwrap().contains("changed"));
    }

    fn seed_hold(root: &Path, checkout: &Path) {
        for args in [
            &["go", "app-1", "--owner"][..],
            &[
                "hold",
                "app-1",
                "--reason",
                "Check results",
                "--waits-on",
                "owner",
            ],
        ] {
            assert!(
                docket(root)
                    .current_dir(checkout)
                    .env("HC_TERMINAL_ID", "t42")
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }
}
