use super::{COMPLETE, Model, Session};
use docket_core::{Repository, TicketType};
use gpui::px;
use std::{fs, io::Write as _, path::Path, process::Command};

const FIRST: &str = "builds/test-7/evidence/lead.png";
const NEXT: &str = "builds/test-7/evidence/narrow.png";

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn seed(s: &Session, body: &str) -> Repository {
    let root = s.dir.path().join("alpha");
    let put = |path, text: &str| {
        fs::File::create_new(root.join(path))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    };
    put(
        "docket.toml",
        "prefix = 'test'\ncode_repo = '.'\nwork_branch = 'main'\n",
    );
    put(".gitignore", "builds/*/evidence/\n");
    git(&root, &["add", "docket.toml", ".gitignore"]);
    git(
        &root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.test",
            "commit",
            "-qm",
            "Setup",
        ],
    );
    let mut ticket =
        docket_core::parse(&COMPLETE.replace("status: open", "status: deferred")).unwrap();
    ticket.id = "test-7".into();
    ticket.title = "Export clips".into();
    ticket.ticket_type = TicketType::Bug;
    ticket.labels.push("design".into());
    ticket.body = body.into();
    put("tickets/test-7.md", &docket_core::print(&ticket).unwrap());
    Repository::load(&root).unwrap()
}

fn open(body: &str, width: f32) -> Session {
    let mut s = Session::sized(width, 810.);
    let repo = seed(&s, body);
    fs::create_dir_all(repo.root.join("builds/test-7/evidence")).unwrap();
    for (path, pixel) in [(FIRST, [20, 90, 178]), (NEXT, [144, 31, 40])] {
        image::RgbImage::from_pixel(60, 30, image::Rgb(pixel))
            .save(repo.root.join(path))
            .unwrap();
    }
    s.shell.update(&mut s.app, |shell, cx| {
        let mut model = Model::default();
        model.add_repo(repo);
        shell.model = Some(model);
        cx.notify();
    });
    s.draw();
    if width < 800. {
        s.hit("Decisions");
    }
    s.hit("decision Export clips");
    s
}

const BODY: &str =
    "## For you\nExport clips.\n\n## How to check\nOpen Export.\n\n## Visual change\nYes\n";

#[test]
fn defect_pictures_go_reader_opens_the_lead_and_the_ordered_viewer() {
    for (width, refs, count) in [
        (1198., vec![FIRST], "View picture"),
        (658., vec![FIRST, NEXT], "View all 2 pictures"),
    ] {
        let mut lines = String::new();
        for url in &refs {
            use std::fmt::Write as _;
            writeln!(&mut lines, "- {url}").unwrap();
        }
        let mut s = open(&format!("{BODY}\n## Pictures\n{lines}"), width);
        assert!(s.visible(count), "missing the picture link");
        assert!(s.visible("Approve test-7") && s.visible("Keep in Backlog test-7"));
        let frame = s.bounds("Open defect picture");
        assert_eq!(frame.size.width, px(252.));
        assert_eq!(frame.size.height, px(140.));
        for label in ["Open defect picture", count] {
            s.hit(label);
            assert_eq!(s.state().viewer.as_deref(), Some(FIRST));
            if refs.len() > 1 {
                s.list_key("right");
                assert_eq!(s.state().viewer.as_deref(), Some(NEXT));
            }
            s.list_key("escape");
            assert!(s.state().viewer.is_none());
        }
    }
}

#[test]
fn defect_pictures_paired_reader_uses_host_bytes_for_local_paths() {
    let mut s = Session::sized(658., 950.);
    let repo = seed(&s, &format!("{BODY}\n## Pictures\n- {FIRST}\n- {NEXT}\n"));
    assert!(!repo.root.join(FIRST).exists() && !repo.root.join(NEXT).exists());
    let png = include_bytes!("../../../docket-platform/icons/docket-16.png");
    s.shell.update(&mut s.app, |shell, _| {
        shell.machines.selected = Some("work_mac".into());
        shell.machines.restart_answers(s.dir.path());
        shell.machines.limit_fixture(&repo);
        for path in [FIRST, NEXT] {
            shell
                .machines
                .image_fixture
                .insert(path.into(), png.to_vec());
        }
    });
    s.draw();
    s.hit("Work approvals");
    s.hit("Show proposal test-7");
    s.hit("View all 2 pictures");
    s.draw();
    assert!(s.visible("1 of 2") && s.visible("viewer zoom 1"));
    s.list_key("right");
    s.draw();
    assert!(s.visible("2 of 2") && s.visible("viewer zoom 1"));
}

#[test]
fn defect_pictures_go_reader_distinguishes_prose_paths_from_missing_pictures() {
    for (body, hint) in [
        (
            format!("{BODY}\n## Details\nPicture: {FIRST}"),
            "The ticket names a file. Attach it to show the picture here.",
        ),
        (BODY.into(), "Attach a picture that shows the defect."),
    ] {
        let mut s = open(&body, 658.);
        assert!(s.visible("No picture attached"));
        assert!(s.visible(hint));
        assert!(!s.visible("Open defect picture"));
        assert!(s.visible("Approve test-7") && s.visible("Keep in Backlog test-7"));
    }
}
