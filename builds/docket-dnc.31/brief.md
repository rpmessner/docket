# Brief: docket-dnc.31 — Graph view: subtle 'humming factory' motion

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-hum on feat/docket-dnc.31-graph-hum. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.31 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.31/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.31 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.31/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: c53b2cddb1a4d52e4fc729b8b27cf6d000205211 (local branch chore/docket-dnc.30-tickets-2: current main plus ticket closures). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The Graph hints that work is flowing, like a factory heard through a wall: present, regular, ignorable. Read `docket show docket-dnc.31`; Ryan's words and the acceptance list are the contract. He wants subtle now and may ask for more later, so build the mechanism cleanly and keep the dial low. Siblings running: notifications, pull request card, build limit, wake-ups (none touch the Graph).

## Read first
AGENTS.md; `docket show docket-dnc.31`; the Graph screen's layout and paint code and its tests; how the answer-feedback animation (docket-dnc.25, builds/docket-dnc.25 if recorded) drives frames, timing and reduced motion in GPUI: reuse that mechanism, do not add a second; the Theme module.

## Decisions already made
- State drives motion, as data: one table mapping ticket state to a motion kind (in progress: running; ready with go mark, direct or inherited: waiting-lit, static; just closed while visible: settle once; everything else: still). A pure function from (state, elapsed) to paint parameters, clock injected.
- Vocabulary, all low amplitude:
  - running node: a slow breathing of its border or a small status light, period about 3 to 4 s, brightness change small enough that a single frame looks normal.
  - flow on edges leaving a running node toward its dependents: a faint dash or dot travelling along the edge, slow (think conveyor, about one edge length in 4 to 6 s), low contrast against the edge colour.
  - settle on close: one short ease-out (about 300 to 400 ms), no bounce.
  - go-marked ready node: a steady small light, no movement.
- No particles, no glow blooms, no sound, no parallax, no motion on the whole canvas. Theme colours only; check the current Omarchy theme and one light theme.
- Phases are offset per node (from the id) so things do not pulse in unison like an alarm.
- Frames are requested only while the Graph is showing and at least one running or settling item exists; otherwise zero animation frames. Cap the frame rate for these slow motions if the mechanism allows (they do not need 60 fps). Measure idle CPU of the scratch window before and after on a still graph and with one running node, and report the numbers.
- Reduced motion: the same states shown statically (running gets the status light at rest).
- One tuning block of named constants (periods, amplitudes, speeds) at the top of the module so the dial is easy to turn later.

## Done when
Acceptance in the ticket except Ryan's own check; tests cover the state table, phase offsets, settle completion, no frames when idle, reduced motion; `scripts/gate.sh` passes; scratch window on workspace 15 silent with a scratch repo that has one in-progress ticket with dependents, one go-marked ready ticket and closed ones.
## Parallel work
Other builds are running on the same base: desktop notifications (docket-platform, new-item detection, config) and one sibling below. Keep edits to shared files (navigation tables, config parsing, skill text, catalog help) minimal and additive; expect to merge main before close-out. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. The boundary test crates/docket-platform/tests/boundary.rs is pinned by checksum: do not change it; if you believe you must, stop and ask the coordinator.

## Skills
tdd for the state mapping and timing functions (pure, clock injected); verify-before-claiming; code-review (Standards, Spec) against the base.

## Report back
What changed, tests, commit SHAs, gate tail. A short screen recording if the machine has a recorder that can capture the scratch window silently (say what you used), otherwise four frames across one cycle. Captures as PNG under builds/docket-dnc.31/evidence/ in the main checkout (before/after pairs cropped to what changed, one full window, stub data only, a caption each). Scratch windows on workspace 15 silent, closed and verified. Then send the report path.
