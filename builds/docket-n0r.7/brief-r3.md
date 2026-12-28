# Brief: docket-n0r.7

## This build
- Ticket: docket-n0r.7
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.7-ticket-rules on feat/docket-n0r.7-ticket-rules
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.7-ticket-rules
- Base: d02f13f66a3dc0b55b537eb8b63d813c083ed621
- Report: ~/dev/utils/docket/builds/docket-n0r.7/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.7: give one ticket stricter or looser rules than its project, shown inline on the ticket page as the owner picked (option A): a "Ticket rules" card under the ticket's status, with the project's rule beside the ticket's and who set it; the save preview warns a looser rule applies at once, even to a running build; the merge answer names the exception as its reason.


## This round
Tip merge of main at 0d061683ebaf2460c65cac62e08e16584f37658c into https://github.com/rpmessner/docket/pull/632 at 5341370fb9b0dfe538e1741061b6a106710ca534 failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging .agents/skills/verify-merge/verify-merge.py
    CONFLICT (content): Merge conflict in .agents/skills/verify-merge/verify-merge.py
    Auto-merging crates/docket-cli/src/args/tests.rs
    CONFLICT (content): Merge conflict in crates/docket-cli/src/args/tests.rs
    Auto-merging crates/docket-cli/src/catalog.rs
    Auto-merging crates/docket-cli/src/main.rs
    Auto-merging crates/docket-cli/src/pull.rs
    Auto-merging crates/docket-cli/src/rules.rs
    Auto-merging crates/docket-cli/tests/guard.rs
    Auto-merging crates/docket-cli/tests/settings.rs
    Auto-merging crates/docket-core/src/consumer_contract.json
    Auto-merging crates/docket-core/src/pull/receipt/store.rs
    Auto-merging crates/docket-core/src/rules.rs
    CONFLICT (content): Merge conflict in crates/docket-core/src/rules.rs
    Auto-merging crates/docket-core/src/rules/tests.rs
    Auto-merging crates/docket-core/src/settings/store.rs
    CONFLICT (content): Merge conflict in crates/docket-core/src/settings/store.rs
    Auto-merging crates/docket-window/src/lib.rs
    Auto-merging crates/docket-window/src/view.rs
    Auto-merging crates/docket-window/src/view/picker.rs
    Auto-merging crates/docket-window/src/view/picker/settings.rs
    Auto-merging crates/docket-window/src/view/picker/settings/say.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for '.agents/skills/verify-merge/verify-merge.py'
    Recorded preimage for 'crates/docket-cli/src/args/tests.rs'
    Recorded preimage for 'crates/docket-core/src/rules.rs'
    Recorded preimage for 'crates/docket-core/src/settings/store.rs'

## Read first
- `AGENTS.md`; `docket show docket-n0r.7` (checklist) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decision 11) and design pack `docs/specs/project-settings.design.md`, plus `builds/docket-n0r.7/evidence/design-pack.md`.
- The picked pictures: `builds/docket-n0r.7/report.md` `Image:` lines (pinned at 8ca202b2) and `docket question show docket-q-c058a0b11b40a254`. The throwaway prototype: local branch `archive/design/docket-n0r.7-ticket-rules` (read, don't merge).
- The settings model and `rules::answer` in docket-core; `docket pull show` merge verdicts; the ticket reader in docket-window.


## Tickets
docket-n0r.7

## Skills
- `tdd`: the exception record (stricter by agent or owner; looser only by the owner, agents refused); `rules::answer` for a ticket with exceptions (stricter wins over the project, looser applies at once); the merge answer names the exception as its reason; CLI to set, show and clear a ticket's exceptions; the ticket card's view model for none, stricter, looser and both.
- `verify-before-claiming`, `code-review` (Risk: merge policy, owner-only records, wire format), `ux-critique` on the captures. Merge-policy change: also run the verify-merge gates below.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Option A as drawn. "Set by you" for the owner, "Set by an agent" for agents; never invented names. Use the settings screen's step names and option labels, never raw identifiers.
- A looser exception is an owner record agents can't write (stored where project settings are, under docket's guarded data folder; if not, say where so the dotfiles guard can follow). One-way changes and protected folders still need the owner's Approve.
- The project's settings and the always-on protections are left alone.


## Scope and boundaries
- docket-core (record, rules, merge answer), docket-cli (set, show, clear; `docket contract --json`), docket-window (ticket card, save preview).
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only (no heredocs, `sed -i` or `cat >>`).
- Running siblings: docket-n0r.9 (settings sync), docket-n0r.13 (install setting, rules), docket-n0r.15 (model defaults), docket-n0r.14 (publishing; pull show review-skip refusal).


## Browser checks
None.


## Design
docket-n0r.7 docket-q-c058a0b11b40a254 40bbc29453f866440435154e3b90ccea796ffb1d042810aa6379bc6662f8c2fc A: rules inline on the ticket page

## Done when
- The tests above pass and every checklist item holds.
- Captures before (cached `origin/main` build) and after, same size, theme and data, for each picked change: `docket-n0r.7/none-1600`, `stricter-1600`, `looser-1600`, `both-1600`, `save-preview-800`, `merge-answer-1600`. Crop like the mockups. Unique basenames. Write `builds/docket-n0r.7/evidence/manifest.json`. Compare each to its mockup and list every difference.
- Final gates, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.7 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`.
- Report with what changed, test names, captures, `Captured: <base> <head>`, a `## Try it` block, and `## Review notes`. Send `[docket-n0r.7 report] PATH` to report-r2.md.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.7 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.7-ticket-rules. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
