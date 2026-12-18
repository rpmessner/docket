use super::pending_request;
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

fn write_ticket(dir: &Path, id: &str, body: &str) {
    fs::File::create(dir.join(format!("{id}.md")))
        .expect("ticket file")
        .write_all(body.as_bytes())
        .expect("write ticket");
}

fn epic_md(id: &str, title: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\ntype: epic\nstatus: open\npriority: 1\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-01\nclosed: null\nclose_reason: null\n---\n\n## For you\nSample epic for capture.\n\n## How to check\nAll child tickets complete.\n\n## Visual change\nNo\n"
    )
}

fn task_md(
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
        "---\nid: {id}\ntitle: \"{title}\"\ntype: task\nstatus: {status}\npriority: {priority}\nparent: {parent}\nblocked_by: {deps}\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-10\nclosed: {closed}\nclose_reason: {close_reason}\n---\n\n## For you\nSample task for capture.\n\n## How to check\nTests pass.\n\n## Visual change\nNo\n"
    )
}

fn populate_acme(tickets: &Path) {
    write_ticket(
        tickets,
        "acme-1",
        &epic_md("acme-1", "Checkout reliability"),
    );
    write_ticket(tickets, "acme-2", &epic_md("acme-2", "Scheduled digest"));
    write_ticket(
        tickets,
        "acme-1.1",
        &task_md(
            "acme-1.1",
            "acme-1",
            "Split payment intent setup from confirmation",
            "closed",
            1,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "acme-1.2",
        &task_md(
            "acme-1.2",
            "acme-1",
            "Persist idempotency keys per checkout attempt",
            "in_progress",
            1,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "acme-1.3",
        &task_md(
            "acme-1.3",
            "acme-1",
            "Verify webhook retry schedule and dead-letter queue",
            "open",
            1,
            &["acme-1.2"],
        ),
    );
    write_ticket(
        tickets,
        "acme-1.4",
        &task_md(
            "acme-1.4",
            "acme-1",
            "Emit structured receipt audit events on capture",
            "open",
            2,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "acme-2.1",
        &task_md(
            "acme-2.1",
            "acme-2",
            "Batch daily digest queries by workspace timezone",
            "open",
            2,
            &[],
        ),
    );
    write_ticket(
        tickets,
        "acme-2.2",
        &task_md(
            "acme-2.2",
            "acme-2",
            "Retry transient SMTP 4xx errors with jitter",
            "open",
            2,
            &["acme-2.1"],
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
            options: vec!["Keep 30 days".into(), "Trim after 14 days".into()],
            recommendation: Some("Keep 30 days".into()),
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

fn init_git(repo: &Path, name: &str) {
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

fn fixture_shell() -> (Shell, tempfile::TempDir) {
    isolate_herdr();
    let dir = tempfile::tempdir_in(std::env::temp_dir().canonicalize().expect("temp root"))
        .expect("tempdir");
    let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
    shell.pulls.path = Some(dir.path().into());
    shell.machines.strip_fixture(&["studio", "mini"]);

    let mut model = Model::default();
    for (name, prefix) in [("acme", "acme"), ("beacon", "bcn"), ("cobalt", "cbt")] {
        let repo = dir.path().join(name);
        let tickets = repo.join("tickets");
        fs::create_dir_all(&tickets).expect("tickets");
        if name == "acme" {
            populate_acme(&tickets);
        } else {
            write_ticket(
                &tickets,
                &format!("{prefix}-1"),
                &epic_md(&format!("{prefix}-1"), "Core service rollout"),
            );
        }
        init_git(&repo, name);
        if name == "acme" {
            add_question(
                &repo,
                prefix,
                "acme-1.3",
                "Keep dead-letter payloads for 14 or 30 days?",
                "30 days covers invoice disputes; 14 days keeps the table half the size.",
                &mut model,
            );
        } else if name == "beacon" {
            add_question(
                &repo,
                prefix,
                "bcn-1",
                "Ship nightly builds from main?",
                "Nightly artifacts help catch packaging regressions early.",
                &mut model,
            );
            add_question(
                &repo,
                prefix,
                "bcn-1",
                "Retain seven or fourteen snapshots?",
                "Seven snapshots fit comfortably in the current bucket quota.",
                &mut model,
            );
        }
        model.add_repo(docket_core::Repository::load(&repo).expect("load"));
    }

    model.requests = vec![pending_request(&dir.path().join("atlas-web"))];
    shell.model = Some(model);
    (shell, dir)
}

#[test]
fn request_button_evidence_capture() {
    let target = std::env::var_os("DOCKET_REQUEST_BUTTON_SHOTS").map(PathBuf::from);
    let phase =
        std::env::var("DOCKET_REQUEST_BUTTON_PHASE").unwrap_or_else(|_| String::from("after"));
    let cases: &[(&str, docket_platform::Appearance, u16)] = if target.is_some() {
        &[
            ("dark", Dark, 1198),
            ("light", Light, 1198),
            ("dark", Dark, 658),
            ("light", Light, 658),
        ]
    } else {
        &[("dark", Dark, 1198)]
    };

    for &(theme_name, appearance, width) in cases {
        let (shell, dir) = fixture_shell();
        let mut s = Session::with_shell(shell, dir, f32::from(width), 720.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            cx.notify();
        });
        s.draw();
        let png = s.shell.update(&mut s.app, |shell, _| {
            let (reply, bytes) = shell.request(Request::Shot);
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        if let Some(out) = &target {
            fs::create_dir_all(out).expect("create evidence dir");
            let path = out.join(format!("{width}-{theme_name}-{phase}.png"));
            drop(fs::remove_file(&path));
            docket_platform::save_capture(&path, &png).expect("save png");
        }
    }
}
