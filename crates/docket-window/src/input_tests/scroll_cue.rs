use super::Session;
use crate::theme::Theme;
use crate::{Event, Model, Shell, journal::Journal};
use docket_core::question::{Draft, Kind, Questions};
use docket_platform::Appearance::{Dark, Light};
use docket_wire::Request;
use gpui::{Bounds, Pixels, PlatformInput, ScrollDelta, ScrollEvent, point, px};
use std::fs;
use std::io::Write;
use std::path::Path;

struct TaskSpec {
    id: &'static str,
    title: &'static str,
    parent: &'static str,
    status: &'static str,
    priority: u8,
    blocked_by: &'static [&'static str],
}

const TASKS: &[TaskSpec] = &[
    TaskSpec {
        id: "acme-1.1",
        title: "Split payment intent setup from confirmation",
        parent: "acme-1",
        status: "closed",
        priority: 1,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-1.2",
        title: "Persist idempotency keys per checkout attempt",
        parent: "acme-1",
        status: "in_progress",
        priority: 1,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-1.3",
        title: "Verify webhook retry schedule and dead-letter queue",
        parent: "acme-1",
        status: "open",
        priority: 1,
        blocked_by: &["acme-1.1", "acme-1.2"],
    },
    TaskSpec {
        id: "acme-1.4",
        title: "Surface declined card recovery guidance inline",
        parent: "acme-1",
        status: "open",
        priority: 2,
        blocked_by: &["acme-1.3"],
    },
    TaskSpec {
        id: "acme-1.5",
        title: "Add currency rounding regression tests for JPY and EUR",
        parent: "acme-1",
        status: "open",
        priority: 2,
        blocked_by: &["acme-1.3"],
    },
    TaskSpec {
        id: "acme-1.6",
        title: "Emit structured receipt audit events on capture",
        parent: "acme-1",
        status: "open",
        priority: 2,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-1.7",
        title: "Guard duplicate refund requests in settlement worker",
        parent: "acme-1",
        status: "open",
        priority: 1,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-1.8",
        title: "Document stripe webhook rotation runbook",
        parent: "acme-1",
        status: "open",
        priority: 3,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.1",
        title: "Batch daily digest queries by workspace timezone",
        parent: "acme-2",
        status: "open",
        priority: 2,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.2",
        title: "Deduplicate mention alerts within five-minute window",
        parent: "acme-2",
        status: "open",
        priority: 2,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.3",
        title: "Add unsubscribe link signing and expiry check",
        parent: "acme-2",
        status: "open",
        priority: 1,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.4",
        title: "Throttle bursty webhook notifications per channel",
        parent: "acme-2",
        status: "open",
        priority: 2,
        blocked_by: &["acme-2.1"],
    },
    TaskSpec {
        id: "acme-2.5",
        title: "Render compact mobile email template for summaries",
        parent: "acme-2",
        status: "open",
        priority: 3,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.6",
        title: "Backfill default notification preferences for legacy users",
        parent: "acme-2",
        status: "open",
        priority: 2,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.7",
        title: "Track bounce rates and pause failing endpoints",
        parent: "acme-2",
        status: "open",
        priority: 2,
        blocked_by: &[],
    },
    TaskSpec {
        id: "acme-2.8",
        title: "Clean up expired delivery receipts older than 90 days",
        parent: "acme-2",
        status: "open",
        priority: 3,
        blocked_by: &[],
    },
];

const READER_BODY: &str = "\
## For you
Webhook deliveries retry with exponential backoff up to 24 hours before moving to the dead-letter queue so transient gateway outages never drop paid orders.

## Why now
Two recent gateway hiccups left paid carts stuck in pending state until operators replayed events manually.

## Touches
- `worker/webhooks/retry.rs`
- `worker/webhooks/dlq.rs`
- `migrations/20261210_webhook_dlq.sql`

## How to check
Replay a failing endpoint through 5 backoff intervals and confirm it lands in the dead-letter table with the last HTTP status and payload hash.";

const DEFAULT_BODY: &str = "\
## For you
Scoped implementation task.

## How to check
Unit and integration tests pass.";

fn write_ticket(dir: &Path, id: &str, text: &str) {
    fs::File::create_new(dir.join(format!("{id}.md")))
        .expect("ticket file")
        .write_all(text.as_bytes())
        .expect("write ticket");
}

fn task_markdown(spec: &TaskSpec, body: &str) -> String {
    let deps = if spec.blocked_by.is_empty() {
        "[]".to_owned()
    } else {
        format!("[{}]", spec.blocked_by.join(", "))
    };
    let closed = if spec.status == "closed" {
        "2026-12-14"
    } else {
        "null"
    };
    let close_reason = if spec.status == "closed" {
        "\"Verified in staging\""
    } else {
        "null"
    };
    format!(
        "---\nid: {}\ntitle: \"{}\"\ntype: task\nstatus: {}\npriority: {}\nparent: {}\nblocked_by: {deps}\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-10\nclosed: {closed}\nclose_reason: {close_reason}\n---\n{body}\n",
        spec.id, spec.title, spec.status, spec.priority, spec.parent
    )
}

fn epic_markdown(id: &str, title: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{title}\"\ntype: epic\nstatus: open\npriority: 1\nparent: null\nblocked_by: []\nrelated: []\nsupersedes: []\ndiscovered_from: null\nlabels: []\ncreated: 2026-12-08\nclosed: null\nclose_reason: null\n---\n## For you\nCoordinated work for {title}.\n\n## How to check\nAll child tasks pass verification.\n"
    )
}

fn populate_acme(repo: &Path, tickets: &Path) {
    write_ticket(
        tickets,
        "acme-1",
        &epic_markdown("acme-1", "Checkout flow overhaul"),
    );
    write_ticket(
        tickets,
        "acme-2",
        &epic_markdown("acme-2", "Notifications and digests"),
    );
    for spec in TASKS {
        let body = if spec.id == "acme-1.3" {
            READER_BODY
        } else {
            DEFAULT_BODY
        };
        write_ticket(tickets, spec.id, &task_markdown(spec, body));
    }
    let docs = repo.join("builds/acme-1.3");
    fs::create_dir_all(&docs).expect("docs");
    let mut long_design = String::from("# Design notes\nBackoff intervals and DLQ schema.\n\n");
    for i in 1..=35 {
        use std::fmt::Write as _;
        writeln!(
            long_design,
            "Step {i}: persist attempt metadata and schedule next retry interval.\n"
        )
        .expect("write design step");
    }
    for (file, content) in [
        (
            "brief.md",
            "# Brief: acme-1.3\nImplement bounded webhook retries.",
        ),
        ("design.md", long_design.as_str()),
        ("loop.md", "# Loop\nIteration log."),
        ("report.md", "# Report\nVerification results."),
        ("notes.md", "# Notes\nEdge cases."),
    ] {
        fs::File::create_new(docs.join(file))
            .expect("doc file")
            .write_all(content.as_bytes())
            .expect("write doc");
    }
}

fn add_question(repo: &Path, model: &mut Model) {
    fs::File::create(repo.join("docket.toml"))
        .expect("config")
        .write_all(b"prefix = 'acme'\n")
        .expect("write");
    let store = Questions::open(repo).expect("question store");
    let question = store
        .create(Draft {
            kind: Kind::Choice,
            ticket: Some("acme-1.3".into()),
            pull: None,
            title: "Keep dead-letter payloads for 14 or 30 days?".into(),
            ask: "30 days matches invoice disputes; 14 days keeps the table half the size.".into(),
            options: vec!["30 days".into(), "14 days".into()],
            recommendation: Some("30 days".into()),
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

fn fixture_shell() -> (Shell, tempfile::TempDir) {
    super::isolate_herdr();
    let dir = tempfile::tempdir_in(std::env::temp_dir().canonicalize().expect("temp root"))
        .expect("tempdir");
    let mut shell = Shell::empty(Some(Journal(dir.path().to_owned())));
    shell.pulls.path = Some(dir.path().into());
    let mut model = Model::default();

    for (name, rich) in [("acme", true), ("beacon", false)] {
        let repo = dir.path().join(name);
        let tickets = repo.join("tickets");
        fs::create_dir_all(&tickets).expect("tickets");
        if rich {
            populate_acme(&repo, &tickets);
        } else {
            write_ticket(
                &tickets,
                "bcn-1",
                &epic_markdown("bcn-1", "Telemetry exporter"),
            );
        }
        let url = format!("git@github.com:demo/{name}.git");
        for args in [vec!["init", "-q"], vec!["remote", "add", "origin", &url]] {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(&repo)
                    .status()
                    .expect("git")
                    .success()
            );
        }
        if rich {
            add_question(&repo, &mut model);
        }
        model.add_repo(docket_core::Repository::load(&repo).expect("load"));
    }
    shell.model = Some(model);
    (shell, dir)
}

fn shot_bytes(s: &mut Session) -> Vec<u8> {
    s.draw();
    s.shell.update(&mut s.app, |shell, _| {
        let (reply, bytes) = shell.request(Request::Shot);
        assert!(!bytes.is_empty(), "{reply:?}");
        bytes
    })
}

fn capture_shot(s: &mut Session, name: &str) -> Vec<u8> {
    let png = shot_bytes(s);
    if let Some(dir) = std::env::var_os("DOCKET_SCROLL_CUE_SHOTS") {
        let mut filename = name.to_owned();
        if let Ok(suffix) = std::env::var("DOCKET_SCROLL_CUE_SUFFIX") {
            filename.push_str(&suffix);
        }
        filename.push_str(".png");
        let out = Path::new(&dir);
        fs::create_dir_all(out).expect("capture dir");
        let path = out.join(filename);
        drop(fs::remove_file(&path));
        docket_platform::save_capture(&path, &png).expect("save png");
    }
    png
}

fn channel_delta(a: [u8; 3], b: [u8; 3]) -> u32 {
    u32::from(a[0].abs_diff(b[0]))
        .saturating_add(u32::from(a[1].abs_diff(b[1])))
        .saturating_add(u32::from(a[2].abs_diff(b[2])))
}

fn pixel_rgb(frame: &image::RgbaImage, x: u32, y: u32) -> [u8; 3] {
    let p = frame.get_pixel(
        x.min(frame.width().saturating_sub(1)),
        y.min(frame.height().saturating_sub(1)),
    );
    [p.0[0], p.0[1], p.0[2]]
}

/// Checks whether the rendered frame contains the centered 36x3 bottom handle
/// mark contrasting against the flanking edge on both sides.
fn has_bottom_handle(frame: &image::RgbaImage, bounds: Bounds<Pixels>, win_width: u32) -> bool {
    let scale = |p: Pixels| {
        u32::from(p)
            .saturating_mul(frame.width())
            .checked_div(win_width)
            .unwrap_or(0)
    };
    let left = scale(bounds.left());
    let right = scale(bounds.right());
    let bottom = scale(bounds.bottom());
    let center_x = left.saturating_add(right.saturating_sub(left) / 2);
    let y = bottom.saturating_sub(scale(px(5.)));
    let flank = scale(px(32.));
    let bar = pixel_rgb(frame, center_x, y);
    let left_flank = pixel_rgb(frame, center_x.saturating_sub(flank), y);
    let right_flank = pixel_rgb(frame, center_x.saturating_add(flank), y);
    channel_delta(bar, left_flank) >= 40 && channel_delta(bar, right_flank) >= 40
}

fn has_top_fade(
    frame: &image::RgbaImage,
    bounds: Bounds<Pixels>,
    win_width: u32,
    before_frame: &image::RgbaImage,
) -> bool {
    let scale = |p: Pixels| {
        u32::from(p)
            .saturating_mul(frame.width())
            .checked_div(win_width)
            .unwrap_or(0)
    };
    let left = scale(bounds.left());
    let right = scale(bounds.right());
    let top = scale(bounds.top());
    let y = top.saturating_add(scale(px(2.)));
    let mut diffs = 0_u32;
    let step = scale(px(12.)).max(1);
    let mut x = left.saturating_add(step);
    while x < right.saturating_sub(step) {
        if channel_delta(pixel_rgb(frame, x, y), pixel_rgb(before_frame, x, y)) > 0 {
            diffs = diffs.saturating_add(1);
        }
        x = x.saturating_add(step);
    }
    diffs > 0
}

fn add_extra_questions(repo: &Path, model: &mut Model, count: usize) {
    let store = Questions::open(repo).expect("question store");
    for i in 1..=count {
        let question = store
            .create(Draft {
                kind: Kind::Choice,
                ticket: Some("acme-1.3".into()),
                pull: None,
                title: format!("Retention policy option {i} for dead-letter queue?"),
                ask: "Pick a bounded retention window so storage stays predictable.".into(),
                options: vec!["30 days".into(), "14 days".into()],
                recommendation: Some("30 days".into()),
                evidence: Vec::new(),
                asked_by: None,
            })
            .expect("create extra question");
        model
            .questions
            .entry(repo.to_path_buf())
            .or_default()
            .push(question);
    }
}

#[test]
fn overflowing_list_shows_bottom_handle_and_fitting_questions_shows_none() {
    for appearance in [Dark, Light] {
        let (shell, dir) = fixture_shell();
        let app = gpui::HeadlessAppContext::with_platform(
            docket_platform::headless_text_system(),
            std::sync::Arc::new(()),
            docket_platform::current_headless_renderer,
        );
        // Keep the single question clear of the bottom even with wider native text.
        let mut s = Session::with_app(app, shell, dir, 1198., 768.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            shell.activate(Event::ShowList, None, cx);
        });
        s.draw();
        s.hit("Questions");
        s.draw();
        // Read pixels in the frame whose layout the scroll handles measured.
        let frame = docket_platform::headless_frame(&mut s.app, s.handle.into()).unwrap();
        let overflow = s
            .shell
            .update(&mut s.app, |shell, _| shell.scroll.questions.max_offset().y);
        assert!(
            overflow < px(2.),
            "Questions ({appearance:?}) overflow: {overflow:?}"
        );
        let list_bounds = s.bounds("list viewport");
        let questions_bounds = s.bounds("questions viewport");
        assert!(
            has_bottom_handle(&frame, list_bounds, 1198),
            "overflowing List ({appearance:?}) missing bottom edge handle at {list_bounds:?}"
        );
        assert!(
            !has_bottom_handle(&frame, questions_bounds, 1198),
            "fitting Questions ({appearance:?}) unexpectedly shows bottom handle at {questions_bounds:?}"
        );
    }
}

#[test]
fn overflowing_reader_shows_bottom_handle_and_clears_at_bottom() {
    for appearance in [Dark, Light] {
        let (shell, dir) = fixture_shell();
        let mut s = Session::with_shell(shell, dir, 658., 720.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            shell.activate(Event::ShowList, None, cx);
            shell.activate(Event::Pick, Some("acme-1.3".into()), cx);
        });
        let png = shot_bytes(&mut s);
        let frame = image::load_from_memory(&png).expect("png").into_rgba8();
        let bounds = s.bounds("reader viewport");
        assert!(
            has_bottom_handle(&frame, bounds, 658),
            "overflowing reader ({appearance:?}) missing bottom edge handle at {bounds:?}"
        );

        // Real wheel scroll must pass through the overlay and move the reader.
        let center = bounds.center();
        s.dispatch(PlatformInput::Scroll(ScrollEvent {
            position: center,
            delta: ScrollDelta::Pixels(point(px(0.), px(-80.))),
            ..ScrollEvent::default()
        }));
        let mid_png = shot_bytes(&mut s);
        let mid_frame = image::load_from_memory(&mid_png).expect("png").into_rgba8();
        let offset_y = s
            .shell
            .update(&mut s.app, |shell, _| shell.scroll.drawer.offset().y);
        assert!(
            offset_y < px(0.),
            "wheel scroll did not move reader ({offset_y:?})"
        );
        assert!(
            has_bottom_handle(&mid_frame, bounds, 658),
            "mid-scroll reader ({appearance:?}) missing bottom handle"
        );
        assert!(
            has_top_fade(&mid_frame, bounds, 658, &frame),
            "mid-scroll reader ({appearance:?}) did not update top edge"
        );

        // Scrolling to the bottom clears the bottom handle mark.
        s.shell.update(&mut s.app, |shell, cx| {
            let max = shell.scroll.drawer.max_offset();
            shell.scroll.drawer.set_offset(point(px(0.), -max.y));
            cx.notify();
        });
        let bottom_png = shot_bytes(&mut s);
        let bottom_frame = image::load_from_memory(&bottom_png)
            .expect("png")
            .into_rgba8();
        assert!(
            !has_bottom_handle(&bottom_frame, bounds, 658),
            "reader at bottom ({appearance:?}) still shows bottom handle"
        );

        // Clicking a document link inside the wrapped reader must open the document
        // drawer, which also displays the bottom handle when its content overflows.
        s.shell.update(&mut s.app, |shell, cx| {
            shell.scroll.drawer.set_offset(point(px(0.), px(0.)));
            cx.notify();
        });
        s.draw();
        s.hit("design.md");
        let doc_png = shot_bytes(&mut s);
        let doc_frame = image::load_from_memory(&doc_png).expect("png").into_rgba8();
        let doc_open = s
            .shell
            .update(&mut s.app, |shell, _| shell.screen.document());
        assert!(
            doc_open,
            "clicking design.md through overlay did not open document"
        );
        let doc_bounds = s.bounds("document viewport");
        assert!(
            has_bottom_handle(&doc_frame, doc_bounds, 658),
            "overflowing document drawer ({appearance:?}) missing bottom handle at {doc_bounds:?}"
        );
    }
}

#[test]
fn board_timeline_and_overflowing_questions_show_edge_cue() {
    for appearance in [Dark, Light] {
        let (mut shell, dir) = fixture_shell();
        let acme = dir.path().join("acme");
        add_extra_questions(&acme, shell.model.as_mut().expect("model"), 3);
        let mut s = Session::with_shell(shell, dir, 1198., 380.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            shell.activate(Event::Home, None, cx);
        });
        s.draw();
        s.hit("Questions");
        let map_png = shot_bytes(&mut s);
        let map_frame = image::load_from_memory(&map_png).expect("png").into_rgba8();
        let overview_bounds = s.bounds("overview viewport");
        let questions_bounds = s.bounds("questions viewport");
        assert!(
            !has_bottom_handle(&map_frame, overview_bounds, 1198),
            "fitting Board overview ({appearance:?}) unexpectedly shows bottom handle at {overview_bounds:?}"
        );
        assert!(
            has_bottom_handle(&map_frame, questions_bounds, 1198),
            "overflowing Questions ({appearance:?}) missing bottom handle at {questions_bounds:?}"
        );

        // Open acme-1 on the Board so its lanes overflow vertically.
        s.hit("tile-acme-1");
        let board_png = shot_bytes(&mut s);
        let board_frame = image::load_from_memory(&board_png)
            .expect("png")
            .into_rgba8();
        let board_bounds = s.bounds("board viewport");
        assert!(
            has_bottom_handle(&board_frame, board_bounds, 1198),
            "overflowing Board ({appearance:?}) missing bottom handle at {board_bounds:?}"
        );

        s.shell.update(&mut s.app, |shell, cx| {
            shell.activate(Event::ShowTimeline, None, cx);
        });
        let timeline_png = shot_bytes(&mut s);
        let timeline_frame = image::load_from_memory(&timeline_png)
            .expect("png")
            .into_rgba8();
        let timeline_bounds = s.bounds("timeline viewport");
        assert!(
            has_bottom_handle(&timeline_frame, timeline_bounds, 1198),
            "overflowing Timeline ({appearance:?}) missing bottom handle at {timeline_bounds:?}"
        );
    }
}

#[test]
fn scroll_cue_evidence_frames() {
    for (theme_name, appearance) in [("dark", Dark), ("light", Light)] {
        let (shell, dir) = fixture_shell();
        let mut s = Session::with_shell(shell, dir, 1198., 720.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            shell.activate(Event::ShowList, None, cx);
        });
        let split_png = capture_shot(&mut s, &format!("1198-{theme_name}"));
        let split_img = image::load_from_memory(&split_png)
            .expect("split png")
            .into_rgba8();
        assert_eq!(split_img.dimensions(), (1198, 720));

        let (shell, dir) = fixture_shell();
        let mut s = Session::with_shell(shell, dir, 658., 720.);
        s.app
            .simulate_window_scale_factor_change(s.handle.into(), 1.);
        s.shell.update(&mut s.app, |shell, cx| {
            shell.model.as_mut().unwrap().theme =
                Theme::default().resolve(Some(appearance)).pinned();
            shell.activate(Event::ShowList, None, cx);
            shell.activate(Event::Pick, Some("acme-1.3".into()), cx);
        });
        let narrow_png = capture_shot(&mut s, &format!("658-{theme_name}"));
        let narrow_img = image::load_from_memory(&narrow_png)
            .expect("narrow png")
            .into_rgba8();
        assert_eq!(narrow_img.dimensions(), (658, 720));
    }
}
