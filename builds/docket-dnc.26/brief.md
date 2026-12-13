# Brief: docket-dnc.26 — Window: open evidence that is not Markdown

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-evidence on feat/docket-dnc.26-open-evidence. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.26 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.26/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.26 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.26/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 8806e8ad90010d2e6e2a9751cf9515d01082a684 (branch chore/remove-interim-view, which holds the ticket).

## Goal
Ryan was asked to choose between three HTML mock-ups and could not view them from the window. After this build, any evidence item, and any link inside a rendered document, that points at a local file can be opened where it is listed: HTML in the browser, images in an in-window viewer, other files with the desktop default.

## Read first
AGENTS.md; `docket show docket-dnc.26` (Ryan's words and the acceptance list); docs/specs/docket.md and docket.design.md (evidence, drawer, documents, decision 22b, "Herdr runs, docket records"); crates/docket-window: questions/cards.rs (URLs already use cx.open_url), drawer.rs, prose.rs; docket-core's evidence resolution.

## Decisions already made (coordinator's design; record any you change and why)
- Routing by resolved type: Markdown → drawer, as now. Images (png, jpg, jpeg, gif, webp, svg if GPUI renders it, else treat as other) → in-window viewer. HTML and every other local file → the desktop default through the platform opener (probe what GPUI 0.3 offers for local paths, e.g. open_url with a file URL or its open-with-system call; fall back to spawning xdg-open). http(s) → browser, as now.
- Viewer: a modal layer over the window, image fitted to the window, wheel or +/- zoom, drag to pan when zoomed, left/right between the images of the same question or document, a caption with the repo-relative path and "n of m", Esc or click outside closes, and an "Open in image viewer" control (desktop default; on this machine that is Omarchy's viewer). It is its own small state machine on the house skeleton (closed, open at index, zoom/pan), not flags scattered in the view.
- Safety: open only paths that resolve, after symlinks, inside the repo that owns the question or document, and http(s) URLs. Never pass a path through a shell. Outside, missing or unreadable paths show a short message on the card or drawer and open nothing. Gitignored files inside the repo (builds/*/evidence/) are allowed: that is where mock-ups live.
- Evidence that is a folder: list its openable files in the drawer (index.html first if present). Keep it simple; say what you chose.
- A path written in a question's ask text or a document that resolves to a repo file becomes a link with the same routing (the triage question names builds/docket-dnc.24/evidence/index.html only in its ask text). If that is too wide for one slice, make Markdown links and evidence items work and report the rest.
- Agents: `docket ui send evidence ID N` keeps working and now routes by type; add `docket ui send viewer next|previous|close` or the nearest fit, and `docket ui state` reports an open viewer and its path. In tests and under an env var DOCKET_NO_EXTERNAL_OPEN=1 external opens are recorded, not performed, so no browser is launched by the suite or by you on Ryan's desktop.
- Another build (docket-dnc.25, answer feedback) is changing the Questions cards at the same time: keep your edits to cards.rs small and additive. No new dependency without asking. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Test data and windows
Never answer a real question and never drive or close Ryan's window (check `docket ui state` pid). Use a scratch repo with its own questions, evidence images and an HTML file, in a scratch window with isolated XDG_RUNTIME_DIR and XDG_STATE_HOME (docket only; WAYLAND_DISPLAY as an absolute path to the real socket) and DOCKET_NO_EXTERNAL_OPEN=1.

## Skills
tdd at the routing function, the path guard and the viewer state step, and through GPUI dispatch as existing window tests do; verify-before-claiming; code-review (Standards, Spec, Risk for the path guard) against the base.

## Done when
Tests cover each route, the path guard (outside, symlink escape, missing), viewer navigation and close, and the recorded-not-performed external open; `scripts/gate.sh` passes; captures of the viewer on a scratch window are in builds/docket-dnc.26/evidence/.

## Report back
What changed, the routing table, the viewer's states table, evidence paths, review findings, commit SHAs, gate tail, and a `## Try it` block. Then send the report path.
