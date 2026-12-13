# Brief: docket-dnc.32 — Docket names a role, not a person

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-owner on refactor/docket-dnc.32-owner-role. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.32 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.32/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.32 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.32/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 218dccf4b159bd9d0b4c4b9202ad5aca85a19f1b (local branch chore/docket-dnc.30-tickets-2: main plus graph motion, pull request 56, and ticket edits). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

Note on these standing rules: they name the person you work for because that is who he is; the product you are editing must not.

## Goal
Docket is a public tool. Its flags, stored formats, type names, help, skill text, window copy, spec, design document and AGENTS.md say "owner", never the owner's first name. Read `docket show docket-dnc.32` including its note: the acceptance list and the decision are the contract. He expects collaborators and more roles later: choose names that leave room (a role value, not a boolean), but build one role.

## Read first
AGENTS.md; `docket show docket-dnc.32`; `git grep -n -i ryan -- crates docs AGENTS.md README.md` (your worklist: every hit is either renamed or listed in the report with why it stays); the question, go and build-limit code paths; docs/specs/docket.md and docket.design.md.

## Decisions already made
- Term: owner. Flag `--owner`. Stored go mark: `go: {"by":"owner","at":"..."}`. Error and type names follow (OwnerOnly). Help: "Only the owner may answer."
- Compatibility, tested: `--ryan` is accepted as a hidden alias (not in help or skill text) and prints one deprecation line on stderr; a stored `by` of the old value parses and is written back as owner on that ticket's next write; nothing rewrites files just for this. `docket check` stays valid on a fixture carrying the old form. Do not touch other repos.
- Spec and design: write the person out as "the owner". Where a decision cites who decided and when ("user, 2026-12-13, question <id>"), keep the citation in that neutral form. Do not delete decisions or change their meaning.
- History stays: tickets/, questions/ and builds/ are records; do not edit them.
- Optional config `owner_name = "..."` for window copy only (default "the owner" / "Owner" as grammar needs); nothing stored in repos uses it.
- Reappearance check: add a workspace test that fails if the name appears in crates/, docs/, AGENTS.md or README.md, with the compat alias and its tests as the only allow-listed places (keep that list in the test, short and explicit). The text guard under guard/ and scripts/ is protected: do not edit; propose in the report if you think it should also live there.
- Report for the coordinator: every place outside this repo likely to call `--ryan` or say the name about docket (house skills, hooks, dotfiles agent instructions): list file paths by grepping ~/dev/utils/skills and ~/dev/dotfiles read-only; do not edit them.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd for the compatibility paths; verify-before-claiming; code-review (Standards, Spec, Risk: stored format and CLI surface) against the base.

## Done when
The grep worklist is empty apart from the listed allow-list; compatibility tests pass; `docket check` valid here; `scripts/gate.sh` passes; a scratch window on workspace 15 silent shows the changed copy (question card, go button tooltip or label, build limit), closed and verified.

## Report back
What changed by area, the stays-list with reasons, the outside-callers list, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.32/evidence/ in the main checkout for any window copy that changed (before/after). Then send the report path.
