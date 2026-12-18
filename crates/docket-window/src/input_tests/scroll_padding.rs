use super::{COMPLETE, Model, Session};
use docket_core::{
    Repository,
    Role::Owner,
    message::{Draft, Messages},
};
use gpui::px;
use std::{
    env,
    fmt::Write as _,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const ID: &str = "docket-dnc.37.17";
const EPIC: &str = "docket-dnc.37";
const LAST_TICKET_LINE: &str = "Verify the last service after midnight.";
const LAST_DOC_LINE: &str = "Final line of the brief that must stay above the bar.";
const LAST_EVIDENCE_LINE: &str = "Final line of linked evidence document.";
const LAST_MESSAGE_LINE: &str = "Final line of inbox message above actions.";
const LAST_REMOTE_LINE: &str = "Final line of remote ticket above approval bar.";
const MIN_BOTTOM_PAD: f32 = 16.;

fn write_file(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::File::create_new(path)
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

fn fixture(width: f32, height: f32) -> Session {
    let mut s = Session::sized(width, height);
    s.app
        .simulate_window_scale_factor_change(s.handle.into(), 1.);
    let root = s.dir.path().join("alpha");
    let tickets = root.join("tickets");
    fs::rename(&tickets, root.join("other")).unwrap();
    fs::create_dir(&tickets).unwrap();
    write_file(&root.join("docket.toml"), "prefix='docket'\n");
    let epic_text = COMPLETE
        .replace("test-1", EPIC)
        .replace("Read me", "Weekend timetable changes")
        .replace("type: task", "type: epic");
    write_file(&tickets.join(format!("{EPIC}.md")), &epic_text);
    let mut ticket_text = COMPLETE
        .replace("test-1", ID)
        .replace(
            "Read me",
            "Restore the last platform change when a dispatcher switches depots",
        )
        .replace("parent: null", &format!("parent: {EPIC}"));
    ticket_text.push_str("\n\n## Notes\n\n- 2026-12-01 Dispatch: See [spec](docs/spec.md).\n");
    for i in 2..=25 {
        writeln!(
            ticket_text,
            "- 2026-12-{i:02} Dispatch: Check schedule line {i} at each depot."
        )
        .unwrap();
    }
    writeln!(ticket_text, "- 2026-12-26 Dispatch: {LAST_TICKET_LINE}").unwrap();
    write_file(&tickets.join(format!("{ID}.md")), &ticket_text);

    let builds = root.join("builds").join(ID);
    let mut brief = String::from("# Brief\n\n");
    for i in 1..=45 {
        writeln!(
            brief,
            "Paragraph {i}: check the departure board and confirm every platform assignment stays visible.\n"
        )
        .unwrap();
    }
    brief.push_str(LAST_DOC_LINE);
    brief.push('\n');
    write_file(&builds.join("brief.md"), &brief);
    write_file(&builds.join("loop.md"), "Loop notes.\n");
    write_file(&builds.join("report.md"), "Final report.\n");

    let mut spec = String::from("# Spec\n\n");
    for i in 1..=45 {
        writeln!(
            spec,
            "Spec paragraph {i}: verify every scroll area above a fixed bottom bar.\n"
        )
        .unwrap();
    }
    spec.push_str(LAST_EVIDENCE_LINE);
    spec.push('\n');
    write_file(&root.join("docs/spec.md"), &spec);

    let mut repo = Repository::load(&root).unwrap();
    for id in [EPIC, ID] {
        repo.edit_go(id, true, Some(Owner)).unwrap();
    }
    let mut model = Model::default();
    model.add_repo(repo);
    s.shell.update(&mut s.app, |shell, _| {
        shell.model = Some(model);
        shell.set_builds(Ok(docket_core::herdr::Snapshot::default()));
        shell.scale = 1.;
    });
    s.draw();
    s
}

fn save_shot(s: &mut Session, name: &str) {
    let Some(dir) = env::var_os("DOCKET_SCROLL_SHOTS") else {
        return;
    };
    s.draw();
    let bytes = s.shell.update(&mut s.app, |shell, _| {
        let (reply, bytes) = shell.request(docket_wire::Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    });
    fs::create_dir_all(&dir).unwrap();
    fs::File::create(PathBuf::from(dir).join(format!("{name}.png")))
        .unwrap()
        .write_all(&bytes)
        .unwrap();
}

fn text_bottom(s: &mut Session, needle: &str) -> gpui::Pixels {
    s.app.update(|cx| {
        cx.global::<super::TextTargets>()
            .0
            .iter()
            .find(|(k, _)| k.contains(needle))
            .map_or_else(
                || panic!("missing text target containing {needle:?}"),
                |(_, v)| v.bounds().bottom(),
            )
    })
}

#[test]
fn reader_and_document_scroll_clear_fixed_bottom_bars() {
    let mut failures = Vec::new();
    for width in [658_u16, 1198] {
        let mut s = fixture(f32::from(width), 700.);
        s.hit(ID);
        s.draw();

        // 1. Ticket reader scrolled to end clears the action footer.
        let vp = s.bounds("reader viewport");
        let max_ticket = s.shell.update(&mut s.app, |shell, _| {
            let max = shell.scroll.drawer.max_offset();
            shell.scroll.drawer.set_offset(-max);
            max
        });
        assert!(max_ticket.y > px(0.));
        s.draw();
        let footer = s.bounds("reader footer");
        let last_ticket = text_bottom(&mut s, LAST_TICKET_LINE);
        save_shot(&mut s, &format!("ticket-{width}"));
        if !(last_ticket + px(MIN_BOTTOM_PAD) <= vp.bottom() && vp.bottom() < footer.top()) {
            failures.push(format!(
                "ticket {width}: last={last_ticket:?} vp_bot={:?} footer_top={:?}",
                vp.bottom(),
                footer.top()
            ));
        }

        // 2. Build document drawer (brief.md) scrolled to end clears the document dock.
        s.shell.update(&mut s.app, |shell, _| {
            shell.scroll.drawer.set_offset(gpui::Point::default());
        });
        s.draw();
        s.hit("brief.md");
        s.draw();
        let max_doc = s.shell.update(&mut s.app, |shell, _| {
            let max = shell.scroll.drawer.max_offset();
            shell.scroll.drawer.set_offset(-max);
            max
        });
        assert!(max_doc.y > px(0.));
        s.draw();
        let dock = s.bounds("document dock");
        let doc_body = s.bounds("reader body");
        // The scroll container's recorded origin moves with its offset, so add the
        // offset back to get the fixed viewport bottom.
        let doc_vp_bot = doc_body.origin.y + max_doc.y + doc_body.size.height;
        let last_doc = text_bottom(&mut s, LAST_DOC_LINE);
        save_shot(&mut s, &format!("doc-{width}"));
        if !(last_doc + px(MIN_BOTTOM_PAD) <= doc_vp_bot && doc_vp_bot < dock.top()) {
            failures.push(format!(
                "doc {width}: last={last_doc:?} vp_bot={doc_vp_bot:?} dock_top={:?}",
                dock.top()
            ));
        }

        // 3. Linked evidence document (evidence_view) scrolled to end clears the document dock.
        s.shell.update(&mut s.app, |shell, _| {
            shell.open_target("docs/spec.md", None, &[]).unwrap();
        });
        s.draw();
        let max_ev = s.shell.update(&mut s.app, |shell, _| {
            let max = shell.scroll.drawer.max_offset();
            shell.scroll.drawer.set_offset(-max);
            max
        });
        assert!(max_ev.y > px(0.));
        s.draw();
        let ev_dock = s.bounds("document dock");
        let ev_body = s.bounds("reader body");
        let ev_vp_bot = ev_body.origin.y + max_ev.y + ev_body.size.height;
        let last_ev = text_bottom(&mut s, LAST_EVIDENCE_LINE);
        save_shot(&mut s, &format!("evidence-{width}"));
        if !(last_ev + px(MIN_BOTTOM_PAD) <= ev_vp_bot && ev_vp_bot < ev_dock.top()) {
            failures.push(format!(
                "evidence {width}: last={last_ev:?} vp_bot={ev_vp_bot:?} dock_top={:?}",
                ev_dock.top()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn message_reader_scroll_clears_action_bar() {
    let mut failures = Vec::new();
    for width in [658_u16, 1198] {
        let mut s = Session::sized(f32::from(width), 700.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        let root = s.dir.path().join("alpha");
        let mut msg_body = String::new();
        for i in 1..=35 {
            writeln!(msg_body, "Paragraph {i} of the inbox message.\n").unwrap();
        }
        msg_body.push_str(LAST_MESSAGE_LINE);
        Messages::open(&root)
            .unwrap()
            .file(Draft {
                author: "build".into(),
                title: "Long inbox message".into(),
                body: msg_body,
                ticket: Some("test-1.1".into()),
                asked: None,
                evidence: vec![],
            })
            .unwrap();
        let mut model = Model::default();
        model.add_repo(Repository::load(&root).unwrap());
        s.shell.update(&mut s.app, |shell, _| {
            shell.model = Some(model);
            shell.scale = 1.;
        });
        s.draw();
        if width < 900 {
            s.hit("Decisions");
            s.draw();
        }
        s.hit("Inbox");
        s.draw();
        s.hit("mail Long inbox message");
        s.draw();
        s.hit("Read full message");
        s.draw();
        let reader_box = s.bounds("message reader");
        for _ in 0..40 {
            s.scroll_at(reader_box.center().x.into(), -200.);
        }
        s.draw();
        let show_less = s.bounds("Show less");
        let last_line = text_bottom(&mut s, LAST_MESSAGE_LINE);
        save_shot(&mut s, &format!("message-{width}"));
        if !(show_less.bottom() + px(MIN_BOTTOM_PAD) <= reader_box.bottom()
            && last_line < show_less.top())
        {
            failures.push(format!(
                "message {width}: last={last_line:?} show_less_bot={:?} reader_bot={:?}",
                show_less.bottom(),
                reader_box.bottom()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn remote_reader_scroll_clears_approval_bar() {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("alpha");
    let path = root.join("tickets/test-1.1.md");
    let ticket = fs::read_to_string(&path).unwrap();
    let (header, _) = ticket.split_once("Hello.").unwrap();
    let mut body = String::from(header);
    body.push_str("Intro paragraph.\n\n## Notes\n\n");
    for i in 1..=35 {
        writeln!(body, "- 2026-12-16 Jo: Note line {i} for remote reader.").unwrap();
    }
    writeln!(body, "- 2026-12-16 Jo: {LAST_REMOTE_LINE}").unwrap();
    fs::File::create(&path)
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    let repo = Repository::load(&root).unwrap();
    shell.machines.selected = Some("work_mac".into());
    shell.machines.limit_fixture(&repo);
    let mut s = Session::with_shell(shell, dir, 1198., 700.);
    s.hit("List");
    s.hit("Open project-a test-1.1");
    s.draw();
    let far_footer = s.bounds("reader footer");
    for _ in 0..40 {
        s.scroll_at(far_footer.center().x.into(), -200.);
    }
    s.draw();
    let last_remote = text_bottom(&mut s, LAST_REMOTE_LINE);
    assert!(
        last_remote + px(MIN_BOTTOM_PAD) <= far_footer.top(),
        "remote reader: last={last_remote:?} footer_top={:?}",
        far_footer.top()
    );
}
