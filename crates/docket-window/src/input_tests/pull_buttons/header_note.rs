use super::{COMPLETE, Model, Session, Write, buttons, fs, stub};
use crate::theme::Theme;
use docket_platform::Appearance::{Dark, Light};
use std::path::Path;

const HEADER_HELP: &str = "Approve records your assent in docket; Send back asks the coordinator for a fix. Neither merges or changes the pull request.";

fn harbor_session(width: u16, height: f32) -> Session {
    let (mut shell, dir) = Session::fixture_shell();
    let root = dir.path().join("harbor");
    fs::rename(dir.path().join("alpha"), &root).unwrap();
    fs::rename(root.join("tickets"), root.join("unused")).unwrap();
    fs::create_dir(root.join("tickets")).unwrap();
    for (i, subject) in [
        "Remember album selections across displays",
        "Share photos with family members",
        "Search by place and date",
    ]
    .iter()
    .enumerate()
    {
        let id = format!("harbor-{}", 37_usize.saturating_add(i));
        let text = COMPLETE
            .replace("test-1", &id)
            .replace("Read me", subject)
            .replace("type: task", "type: epic");
        fs::File::create_new(root.join(format!("tickets/{id}.md")))
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        for (j, title) in [
            "Restore the selected album when switching displays",
            "Keep the import drawer open while indexing external drives",
            "Show the source library in the sidebar",
        ]
        .iter()
        .enumerate()
        {
            let key = format!("{id}.{}", 17_usize.saturating_add(j));
            let text = COMPLETE
                .replace("test-1", &key)
                .replace("Read me", title)
                .replace("parent: null", &format!("parent: {id}"));
            fs::File::create_new(root.join(format!("tickets/{key}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
    let mut model = Model::default();
    model.add_repo(docket_core::Repository::load(&root).unwrap());
    shell.model = Some(model);
    stub(dir.path(), "echo '[]'");
    let mut s = Session::with_shell(shell, dir, f32::from(width), height);
    if width == 658 {
        s.hit("Decisions");
    } else {
        s.shell.update(&mut s.app, |shell, _| {
            shell.set_split(Some(48)).unwrap();
        });
        s.draw();
    }
    if !s.visible("Pull requests") {
        s.hit("›");
        s.draw();
    }
    s.hit("Pull requests");
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        buttons::harbor_help_pair(&mut shell.pulls, &root);
    });
    s.draw();
    s
}

#[test]
fn header_note_sits_between_waiting_header_and_cards() {
    let shot_dir = std::env::var_os("DOCKET_PR_NOTE_SHOTS");
    let stage = std::env::var("DOCKET_PR_NOTE_STAGE").unwrap_or_else(|_| "after".into());
    let configs = [
        (1198_u16, "dark", Dark),
        (1198_u16, "light", Light),
        (658_u16, "dark", Dark),
        (658_u16, "light", Light),
    ];

    for (width, tone, appearance) in configs {
        let mut s = harbor_session(width, 920.);
        s.shell.update(&mut s.app, |shell, _| {
            shell.model.as_mut().unwrap().theme = Theme::default().resolve(Some(appearance));
        });
        s.draw();
        let shot_bytes = s.shell.update(&mut s.app, |shell, cx| {
            shell.scale = 1.;
            shell.graph.capture_motion = Some(cx.reduce_motion());
            let (reply, bytes) = shell.request(docket_wire::Request::Shot);
            shell.graph.capture_motion = None;
            assert!(!bytes.is_empty(), "{reply:?}");
            bytes
        });
        if let Some(folder) = &shot_dir {
            let dest = Path::new(folder).join(format!("{width}-{tone}-{stage}.png"));
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            docket_platform::save_capture(&dest, &shot_bytes).unwrap();
        }
        if stage == "before" && shot_dir.is_some() {
            continue;
        }
        assert!(
            s.visible(HEADER_HELP),
            "{width}-{tone}: header note should be visible"
        );
        let refresh = s.bounds("Refresh");
        let note = s.bounds(HEADER_HELP);
        let first_card = s.bounds("Pull harbor #42");
        let last_card = s.bounds("Pull harbor #41");
        assert!(
            note.top() > refresh.bottom(),
            "{width}-{tone}: note top {:?} should sit below header bottom {:?}",
            note.top(),
            refresh.bottom()
        );
        assert!(
            note.bottom() < first_card.top(),
            "{width}-{tone}: note bottom {:?} should sit above first card top {:?}",
            note.bottom(),
            first_card.top()
        );
        assert!(
            note.size.height > gpui::px(0.),
            "{width}-{tone}: note should have non-zero height"
        );
        assert!(
            note.right() <= gpui::px(f32::from(width)),
            "{width}-{tone}: note right {:?} should fit inside window width {width}",
            note.right()
        );
        let frame = image::load_from_memory(&shot_bytes).unwrap().into_rgba8();
        let [_, br, bg, bb] = s.window_theme().background.to_be_bytes();
        let bg_rgb = [br, bg, bb];
        let scale = frame.width().checked_div(u32::from(width)).unwrap();
        let pixel = |p: gpui::Pixels| u32::from(p).saturating_mul(scale);
        let note_cols = pixel(note.left())..pixel(note.right()).min(frame.width());
        let mut note_rows = pixel(note.top())..pixel(note.bottom()).min(frame.height());
        assert!(
            note_rows.any(|y| note_cols
                .clone()
                .any(|x| frame.get_pixel(x, y).0[..3] != bg_rgb)),
            "{width}-{tone}: header note should paint visible text"
        );
        let below_cols = pixel(last_card.left())..pixel(last_card.right()).min(frame.width());
        let below_top = pixel(last_card.bottom()).saturating_add(8_u32.saturating_mul(scale));
        let below_bottom = below_top
            .saturating_add(48_u32.saturating_mul(scale))
            .min(frame.height());
        for y in below_top..below_bottom {
            for x in below_cols.clone() {
                assert_eq!(
                    frame.get_pixel(x, y).0[..3],
                    bg_rgb,
                    "{width}-{tone}: unexpected ink below last card at ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn header_note_is_constant_across_states_and_hidden_when_empty_or_loading() {
    let mut s = super::fixture(658, 820.);
    let root = s.dir.path().join("alpha");

    // Empty rows: no header note.
    s.shell.update(&mut s.app, |shell, _| {
        buttons::set_empty(&mut shell.pulls, &root);
    });
    s.draw();
    assert!(!s.visible(HEADER_HELP));

    // Loading (rows = None): no header note.
    s.shell.update(&mut s.app, |shell, _| {
        buttons::set_loading(&mut shell.pulls, &root);
    });
    s.draw();
    assert!(!s.visible(HEADER_HELP));

    // All-ready list: shows the same constant header note above the first card.
    super::show(&mut s, &["ready"], false);
    assert!(s.visible(HEADER_HELP));
    assert!(s.bounds(HEADER_HELP).bottom() < s.bounds("pull row").top());

    // All-failing list: shows the exact same constant header note (no state-dependent switch).
    super::show(&mut s, &["failed"], false);
    assert!(s.visible(HEADER_HELP));
    assert!(s.bounds(HEADER_HELP).bottom() < s.bounds("pull row").top());
}
