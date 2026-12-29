use super::*;
use docket_core::Repository;

const DATA: [(&str, &str, &str, [&str; 5]); 6] = [
    (
        "dnc.37",
        "Keep decision history in sync across worktrees when reviewers reopen my project on handoff",
        "brwrd",
        [
            "Restore the selected review after reconnecting to a remote workspace",
            "Keep comments with their original revision",
            "Rebuild the activity index",
            "List the changes that need a second reviewer before the release branch can be merged and keep that list current when a reviewer returns a patch for another pass",
            "Preserve unread markers",
        ],
    ),
    (
        "q4a",
        "Make offline search work across archived projects",
        "wrbdr",
        [
            "Index project notes in the background",
            "Restore saved filters",
            "Include archived replies in search results",
            "Record query timings",
            "Highlight matching words in long titles",
        ],
    ),
    (
        "k6f",
        "Recover interrupted imports without duplicating attachments",
        "brbdd",
        [
            "Retry uploads after a dropped connection",
            "Report partial imports",
            "Skip duplicate files on retry",
            "Store file hashes",
            "Verify download size",
        ],
    ),
    (
        "v2z",
        "Review notifications and quiet hours",
        "rrrdd",
        [
            "Mute alerts during a presentation",
            "Group reminders by project",
            "Preview notification text",
            "Set default hours",
            "Remember time zones",
        ],
    ),
    (
        "m8p",
        "Move release checks into the desktop app",
        "wrrrb",
        [
            "Collect failed checks",
            "Link to the build log",
            "Compare the release with the last tag",
            "Retry cancelled jobs",
            "Refresh the release summary",
        ],
    ),
    (
        "h3j",
        "Keyboard navigation in the project switcher",
        "ddddd",
        [
            "Open search with a shortcut",
            "Cycle through recent projects",
            "Return to the previous tab",
            "Keep focus after closing search",
            "Test keyboard navigation",
        ],
    ),
];
mod breadcrumb;
mod initline;

type Epic<'a> = (&'a str, &'a str, &'a str, [&'a str; 5]);
fn sample(width: f32, rows: bool, data: &[Epic<'_>], height: f32) -> Session {
    sample_with(width, rows, data, height, |_, text| text)
}

fn sample_with(
    width: f32,
    rows: bool,
    data: &[Epic<'_>],
    height: f32,
    proposal: impl Fn(&str, String) -> String,
) -> Session {
    sample_seeded(width, rows, data, height, proposal, |_| {})
}

fn sample_seeded(
    width: f32,
    rows: bool,
    data: &[Epic<'_>],
    height: f32,
    proposal: impl Fn(&str, String) -> String,
    seed: impl FnOnce(&std::path::Path),
) -> Session {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().join("docket");
    seed_board(&root, data, proposal, seed);
    session(sandbox, width, height, rows)
}

pub(super) fn albums(root: &std::path::Path) {
    let mut data = DATA;
    data[1].1 = "Make offline search work across archived projects even when a shared drive is unavailable.";
    data[0].2 = "rrwbd";
    data[0].3 = [
        "Restore the selected album",
        "Keep the toolbar on screen",
        "Follow the active display",
        "Restore the zoom level",
        "Save the library layout",
    ];
    seed_board(root, &data, |_, text| text, |_| {});
}

fn seed_board(
    root: &std::path::Path,
    data: &[Epic<'_>],
    proposal: impl Fn(&str, String) -> String,
    seed: impl FnOnce(&std::path::Path),
) {
    let tickets = root.join("tickets");
    fs::create_dir_all(&tickets).unwrap();
    seed(&tickets);
    for (i, (key, title, states, names)) in data.iter().enumerate() {
        let epic = format!("docket-{key}");
        for (j, name) in std::iter::once(title).chain(names).enumerate() {
            let n = j.saturating_add(16);
            let id = if j == 0 {
                epic.clone()
            } else {
                format!("{epic}.{n}")
            };
            let state = states.chars().nth(j.wrapping_sub(1)).unwrap_or('e');
            let mut text = include_str!("../../../docket-core/tests/fixtures/complete.ticket")
                .replace("test-1", &id)
                .replace("Read me", name)
                .replace("2026-12-12", &format!("2026-12-{:02}", i.saturating_add(1)));
            text = proposal(&id, text);
            if j == 0 {
                text = text.replace("type: task", "type: epic");
            } else {
                text = text.replace("parent: null", &format!("parent: {epic}"));
            }
            if state == 'b' {
                text = text.replace("blocked_by: []", &format!("blocked_by: [{epic}.18]"));
            }
            if state == 'w' {
                text = text.replace("status: open", "status: in_progress");
            }
            if state == 'd' {
                text = text
                    .replace("status: open", "status: closed")
                    .replace("closed: null", "closed: 2026-12-10")
                    .replace("close_reason: null", "close_reason: Verified");
            }
            if matches!(state, 'b' | 'w') || (state == 'r' && j % 2 == 0) {
                text = text.replace(
                    "close_reason: null",
                    "close_reason: null\ngo: {by: owner, at: '2026-12-11T01:02:03Z'}",
                );
            }
            fs::File::create_new(tickets.join(format!("{id}.md")))
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
    }
}
fn session(sandbox: tempfile::TempDir, width: f32, height: f32, rows: bool) -> Session {
    let root = sandbox.path().join("docket");
    let mut shell = Shell::empty(None);
    let mut model = Model::default();
    let repo = Repository::load(&root).unwrap();
    shell.live = Some(
        repo.list(Some("in_progress"), None)
            .iter()
            .map(|ticket| ticket.id.clone())
            .collect(),
    );
    model.add_repo(repo);
    shell.model = Some(model);
    shell.desk.layout = if width > 800. {
        crate::desk::State::Focused
    } else {
        crate::desk::State::NarrowTickets
    };
    if rows {
        // Compare all six epics without changing the normal map entry rule.
        shell.graph.map.load_graph(2);
    }
    Session::with_shell(shell, sandbox, width, height)
}
