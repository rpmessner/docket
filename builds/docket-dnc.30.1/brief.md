# Brief: docket-dnc.30.1 — Go mark: tickets Ryan has approved to build without asking again

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-go on feat/docket-dnc.30.1-go-mark. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.1/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.1 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.1/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 471920442e820dd468407836753e06791882970c (branch chore/feed-epic: main plus this epic's ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan wants docket to keep the coordinator fed. Today `docket ready` means unblocked, not permitted. Give him a go mark: a ticket he marks may be built without asking again, and `docket ready --go` is the coordinator's queue.

## Read first
AGENTS.md; `docket show docket-dnc.30` and `docket show docket-dnc.30.1`; docs/specs/docket.md (ticket file format and decisions on fields, `stage`, read commands, who may answer questions: the `--ryan` rule and how the window acts as Ryan) and docket.design.md; docket-core ticket/codec/repository write path and `ready`; docket-window drawer, board cards, timeline rows; docket-cli catalog and help tests.

## Decisions already made (coordinator's; record any you change and why)
- Storage: an optional front-matter field on the ticket, e.g. `go: {at: <timestamp>}`, written through the same core write path as other edits and validated by `docket check` (unknown shapes refused; a go mark on a closed ticket is cleared at close or reported by check: choose and say). Old files without it are unchanged byte for byte.
- Who may set it: Ryan only, by the same rule docket already uses for answering questions (`--ryan` on the command line; the window acts as Ryan). `docket go ID --ryan` and `docket go ID --clear --ryan`. Agents are told in help and skill.txt never to set it. Be honest in the report about what this does and does not enforce.
- Reading: `docket ready --go [--json]` lists tickets that are ready (as `ready` decides), marked and not in_progress, priority order then id. `docket ls --json` and `show` carry the field. Epics can be marked: a marked epic means its ready children are go (inherit downwards; a child can not opt out in this slice: say if that is wrong).
- Window: a "Go" toggle in the ticket drawer header (clear label for both states: e.g. "Mark go" / "Go · clear"), a small go marker on board cards and Timeline rows from Theme only, and `docket ui send go ID` / `ungo ID` for agents' tests on scratch repos (documented as acting as Ryan, like `ui send answer`: agents must not use it on real repos). The interaction log records it.
- Record this as a new decision in docs/specs/docket.md marked (user, 2026-12-13) with Ryan's words from the epic, and add the field to the design pack's data section.
- No new dependency without asking. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. Another build is working on the sibling ticket at the same time and both add to the navigation table, bars, catalog/help and skill.txt: keep shared-file edits minimal and additive.

## Skills
tdd at the core seam (codec round trip, ready --go, inheritance, check) and through GPUI dispatch for the toggle; verify-before-claiming; code-review (Standards, Spec, Risk for the file format) against the base.

## Done when
Tests as above; byte-for-byte round trip of existing ticket files proven on this repo's tickets; `scripts/gate.sh` passes; captures of the drawer toggle and a marked card in builds/docket-dnc.30.1/evidence/.

## Report back
What changed, the exact file format, what "Ryan only" really enforces, evidence, review findings, commit SHAs, gate tail, a `## Try it` block. Then send the report path.
