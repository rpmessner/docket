# Brief: docket-dnc.30.8 — Pull request card: description and screenshots

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-card on feat/docket-dnc.30.8-pull-request-card. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.8 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.8/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.8 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.8/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2c39fa6434e0b2ba221190ac45c6fc5ade474cd4 (local branch chore/docket-dnc.30-tickets-2: current main plus ticket closures). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan decides on a pull request without leaving docket: opening a row shows a card with the description rendered as Markdown and its screenshots inline, with Approve on the card. Read `docket show docket-dnc.30.8` for the acceptance list. Sibling build: a limit on running builds (config, CLI, a small display).

## Read first
AGENTS.md; `docket show docket-dnc.30.8`; builds/docket-dnc.30.9/report.md and builds/docket-dnc.30.5/report.md (the pulls read already fetches `body`; Approve and its prompt); the ticket drawer's Markdown rendering and the evidence image viewer (builds for docket-dnc.25/26 if recorded); spec decision 22c; docs/platform.md.

## Decisions already made
- Reuse the drawer's Markdown renderer and the existing image viewer; do not write a second renderer. Extend it only for what pull request bodies need and it lacks: tables (needed for before/after pairs), image nodes, diff code blocks. Mermaid shows as code.
- Card presentation: the same drawer pattern the ticket drawer uses, opened by clicking the row outside its buttons, closed the same way. State and navigation through the existing tables.
- Images: URLs in the body are fetched off the UI thread with `gh api` (it carries authentication for private repos; follow GitHub blob `?raw=true` and user-attachments URLs), only from github.com and githubusercontent.com hosts, size-capped, cached on disk under the state directory through docket-platform's path functions, keyed by URL. Decode with what the workspace already has; no new external dependency without asking the coordinator. A failed image shows its alt text and link.
- Two images in a table row sit side by side when the card is wide enough, else stacked.
- Approve on the card calls the same action as the row, including the ticket destination line and prompts.
- Never render remote HTML; treat the body as untrusted text.

## Done when
Acceptance in the ticket except Ryan's own check; tests cover rendering of a body with headings, a table of two images, a diff block, a failed image, an empty body, and Approve from the card; a scratch window shows a stub pull request whose body is a real one from this repo (use the text of pull request 52's description with its image URLs, public); `scripts/gate.sh` passes.

## Parallel work
Other builds are running on the same base: desktop notifications (docket-platform, new-item detection, config) and one sibling below. Keep edits to shared files (navigation tables, config parsing, skill text, catalog help) minimal and additive; expect to merge main before close-out. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. The boundary test crates/docket-platform/tests/boundary.rs is pinned by checksum: do not change it; if you believe you must, stop and ask the coordinator.

## Skills
tdd at the existing seams; verify-before-claiming; code-review (Standards, Spec) against the base.

## Report back
What changed, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.30.8/evidence/ in the main checkout (before/after pairs cropped to what changed, one full window, stub data only, a caption each). Scratch windows on workspace 15 silent, closed and verified. Then send the report path.
