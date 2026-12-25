use crate::{
    Model, Shell,
    input_tests::{Session, isolate_herdr},
    journal::Journal,
    theme::Theme,
};
use docket_core::question::{Draft, Kind, Questions};
use docket_platform::Appearance::{Dark, Light};
use docket_wire::Request;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) fn write_ticket(dir: &Path, id: &str, body: &str) {
    fs::File::create(dir.join(format!("{id}.md")))
        .expect("ticket file")
        .write_all(body.as_bytes())
        .expect("write ticket");
}

pub(super) fn epic_md(id: &str, title: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\ntype: epic\nstatus: open\npriority: 1\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-01\nclosed: null\nclose_reason: null\n---\n\n## For you\nSample epic for top-bar capture.\n\n## How to check\nAll child tickets complete.\n\n## Visual change\nYes\n"
    )
}

pub(super) fn task_md(
    id: &str,
    parent: &str,
    title: &str,
    status: &str,
    priority: u8,
    blocked: &[&str],
) -> String {
    let deps = if blocked.is_empty() {
        String::from("[]")
    } else {
        format!("[{}]", blocked.join(", "))
    };
    let (closed, close_reason) = if status == "closed" {
        ("2026-12-15", "Verified")
    } else {
        ("null", "null")
    };
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\ntype: task\nstatus: {status}\npriority: {priority}\nparent: {parent}\nblocked_by: {deps}\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-10\nclosed: {closed}\nclose_reason: {close_reason}\n---\n\n## For you\nSample task for top-bar capture.\n\n## How to check\nTests pass.\n\n## Visual change\nYes\n"
    )
}

fn populate_dockyard(tickets: &Path) {
    write_ticket(
        tickets,
        "dy-1",
        &epic_md("dy-1", "Top bar project navigation"),
    );
    write_ticket(
        tickets,
        "dy-2",
        &epic_md("dy-2", "Badge contrast and monograms"),
    );
    write_ticket(
        tickets,
        "dy-1.1",
        &task_md(
            "dy-1.1",
            "dy-1",
            "Keep All projects pinned in the project strip",
            "closed",
            1,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "dy-1.2",
        &task_md(
            "dy-1.2",
            "dy-1",
            "Reserve room for All projects before fitting tabs",
            "in_progress",
            1,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "dy-1.3",
        &task_md(
            "dy-1.3",
            "dy-1",
            "Support arrow-key navigation across pinned All projects",
            "open",
            1,
            &["dy-1.2"],
        ),
    );
    write_ticket(
        tickets,
        "dy-1.4",
        &task_md(
            "dy-1.4",
            "dy-1",
            "Keep narrow top-bar layout within 658px",
            "open",
            2,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "dy-2.1",
        &task_md(
            "dy-2.1",
            "dy-2",
            "Distinguish adjacent repo badges at a glance",
            "open",
            2,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "dy-2.2",
        &task_md(
            "dy-2.2",
            "dy-2",
            "Check badge legibility in greyscale and light mode",
            "open",
            2,
            &["dy-2.1"],
        ),
    );
}

fn add_question(
    repo: &Path,
    prefix: &str,
    ticket: &str,
    title: &str,
    ask: &str,
    model: &mut Model,
) {
    let config = repo.join("docket.toml");
    if !config.exists() {
        fs::File::create(&config)
            .expect("config")
            .write_all(format!("prefix = '{prefix}'\n").as_bytes())
            .expect("write");
    }
    let store = Questions::open(repo).expect("question store");
    let question = store
        .create(Draft {
            kind: Kind::Choice,
            ticket: Some(ticket.into()),
            pull: None,
            title: title.into(),
            ask: ask.into(),
            options: vec!["Keep pinned".into(), "Hide when inactive".into()],
            recommendation: Some("Keep pinned".into()),
            evidence: Vec::new(),
            asked_by: None,
        })
        .expect("create");
    model.roots.insert(repo.to_path_buf(), repo.to_path_buf());
    model
        .questions
        .entry(repo.to_path_buf())
        .or_default()
        .push(question);
}

pub(super) fn init_git(repo: &Path, name: &str) {
    let url = format!("git@github.com:demo/{name}.git");
    for args in [vec!["init", "-q"], vec!["remote", "add", "origin", &url]] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo)
                .status()
                .expect("git")
                .success()
        );
    }
}

pub(super) fn fixture_shell() -> (Shell, tempfile::TempDir) {
    fixture_shell_with_last_project("form-bench")
}

pub(super) fn fixture_shell_with_last_project(last_project: &str) -> (Shell, tempfile::TempDir) {
    isolate_herdr();
    let dir = tempfile::tempdir_in(std::env::temp_dir().canonicalize().expect("temp root"))
        .expect("tempdir");
    let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
    shell.pulls.path = Some(dir.path().into());
    shell.machines.strip_fixture(&["studio", "mini"]);

    let mut model = Model::default();
    let specs: &[(&str, &str, usize)] = &[
        ("dockyard", "dy", 1),
        ("dotcraft", "dc", 2),
        ("skyline", "sk", 3),
        ("herald", "hr", 0),
        (last_project, "fb", 1),
    ];
    for &(name, prefix, qcount) in specs {
        let repo = dir.path().join(name);
        let tickets = repo.join("tickets");
        fs::create_dir_all(&tickets).expect("tickets");
        if name == "dockyard" {
            populate_dockyard(&tickets);
        } else {
            write_ticket(
                &tickets,
                &format!("{prefix}-1"),
                &epic_md(&format!("{prefix}-1"), "Workspace navigation updates"),
            );
        }
        init_git(&repo, name);
        for q in 0..qcount {
            let (ticket, title, ask) = if name == "dockyard" {
                (
                    "dy-1.3",
                    "Keep All projects pinned on every single-repo screen?",
                    "Pinning All projects keeps chip coordinates fixed and avoids hunting in Projects.",
                )
            } else {
                (
                    "dc-1",
                    "Confirm top-bar badge distinction?",
                    "Each repository badge should separate at a glance.",
                )
            };
            let title = if q == 0 {
                title.to_owned()
            } else {
                format!("{title} ({q})")
            };
            let fallback_ticket = format!("{prefix}-1");
            add_question(
                &repo,
                prefix,
                if name == "dockyard" {
                    ticket
                } else {
                    &fallback_ticket
                },
                &title,
                ask,
                &mut model,
            );
        }
        model.add_repo(docket_core::Repository::load(&repo).expect("load"));
    }

    shell.model = Some(model);
    shell.repo = 0;
    shell.selected = Some("dy-1.2".into());
    (shell, dir)
}

#[test]
fn topbar_chips_evidence_capture() {
    let target = std::env::var_os("DOCKET_TOPBAR_CHIPS_SHOTS").map(PathBuf::from);
    let phase =
        std::env::var("DOCKET_TOPBAR_CHIPS_PHASE").unwrap_or_else(|_| String::from("after"));
    let views: &[(&str, docket_platform::Appearance, u16)] = if target.is_some() {
        &[
            ("1198-dark", Dark, 1198),
            ("1198-light", Light, 1198),
            ("658-dark", Dark, 658),
            ("658-light", Light, 658),
        ]
    } else {
        &[("1198-dark", Dark, 1198), ("658-light", Light, 658)]
    };

    for &(view_name, appearance, width) in views {
        let (shell, dir) = fixture_shell();
        let mut s = Session::with_shell(shell, dir, f32::from(width), 720.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            cx.notify();
        });
        s.draw();

        let png = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        if let Some(out) = &target {
            fs::create_dir_all(out).expect("create evidence dir");
            let path = out.join(format!("{phase}-{view_name}.png"));
            drop(fs::remove_file(&path));
            docket_platform::save_capture(&path, &png).expect("save png");
        }
    }
}
