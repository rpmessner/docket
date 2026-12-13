# Brief: docket-dnc.10 — Questions screen and answering (stacked on the drawer)

Standing rules from /home/rpmessner/dev/utils/docket/builds/docket-dnc.9/brief.md apply unchanged, with these differences: your drawer branch is published as PR #32 and not yet merged, so stack on it: in your worktree run `git switch --no-track -c feat/docket-dnc.10-questions` from the current tip of feat/docket-dnc.9-drawer (after `git fetch origin && git merge origin/feat/docket-dnc.9-drawer` to pick up the coordinator's records commit). Report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.10/report.md and send `[docket-dnc.10 report] <that path>` to t1. Never run `hc` with XDG_RUNTIME_DIR changed. Ryan wants few interruptions: decide ordinary engineering choices yourself and record them.

## Goal
The Questions screen: Ryan answers agents' questions in the window. Cards for confirm, choice, multi and text questions; each also allows a written answer, "ask for more evidence" and "not now"; evidence entries open in the drawer you just built; answered questions are kept below. Answering writes the question file first, then tells the asker's terminal through Herdr; a failed send leaves the answer recorded and says so. A graph node and a board card whose ticket has an open question carry a badge. This is the only write the window makes.

## Read first
`docket show docket-dnc.10`; docs/specs/docket.md decisions 18 to 21, 22b and the question lifecycle; docs/specs/docket.design.md (Questions screen, states and copy, the question machine); docket-core question modules (record, store, lifecycle) and herdr.rs; `docket help question` and each subcommand; how `docket question answer` on the command line writes and sends today: the window must call the same core functions, not a second implementation.

## Decisions already made
- All writes go through docket-core's existing question lifecycle (the docket-fsm machine there). The window adds no state of its own to a question. If the core lacks an operation the screen needs (for example "ask for more evidence" or "not now"), add it to the core machine with tests and expose it on the command line too, with help.
- Sending to the asker is the existing Herdr seam (best effort). In tests use a stub seam; never send to a real terminal from tests. In your live check use a throwaway terminal you start yourself with plain `hc run` (normal environment) as the asker, running `docket question wait`, in a scratch repo; remove nothing but that terminal's own process by letting it exit.
- Screen states and copy via `ui-patterns`: none waiting; answered and sent; answered, send failed (answer is recorded, how to resend); changing an answer reopens the question and tells the asker.
- Text entry: GPUI 0.3 text input is the risky part. Probe first. If a usable single-line and multi-line input is not feasible in this GPUI version within the gate's lint rules, stop and send the options as a question before building a workaround.
- Navigation and every answer action go through the navigation table, are logged by the journal (never log answer text: log the question id and action only) and are reachable with `docket ui send` (for example `send answer <question id> <choice>`): add help. Since send can now write, `docket ui send` help and `--skill` must say plainly that the open window may be the user's, that answering through send records a real answer, and agents must not answer questions on the user's behalf.
- Badges on board cards and graph nodes for an open question; clicking one goes to that question.
- Pixel sizes stay in the window crate. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.
- Use `docket ui shot` on your own isolated window for every state, wide and narrow; run `ux-critique`. Public evidence pictures only from fixtures or docket's own data.

## Done when
Acceptance boxes on the ticket hold except those needing Ryan live (mark them); the round trip is shown end to end with your throwaway asker (question new, wait, answer through the window by `send`, wait prints the answer and exits 0, file shows answer and history), and again with the asker gone (recorded, card says not delivered, wait run again returns the answer); gate passes.

## Report back
What changed, core machine changes, state copy, shots, the round-trip transcript, ux-critique and review findings, what is left for Ryan, commit SHAs, gate tail. Then send the report path.
