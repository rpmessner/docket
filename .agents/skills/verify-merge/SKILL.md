---
name: verify-merge
description: Check merge approval when changing question transitions, owner roles, evidence, record replay, question JSON or merge command policy.
---

# Verify merge approval

Require one identified open pull, its v1 owner receipt and one literal server pin for the exact live head. See `docs/specs/pull-approval.md` → Contract for the guards. Never authorize from question history after cutover. Watch-only merges remain refused.

The build author runs this before handing off changes to question transitions, owner roles, evidence, replay, question JSON or merge policy. Rerun after either guard changes. From the docket checkout root, with trusted local copies of both policies:

```sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

Tested with Rust 1.100.1 and Cargo.lock, Python 3.14.10, Node 26.13.1 (native TypeScript), Git 2.56.1, Bash, jq 1.8.2 and shfmt 3.14.1. Adjust paths as needed. Put shfmt on PATH (a mise shim resolves from the hooks directory). The script builds the CLI without the window. Inside a temporary HOME it enables the switch, registers one matching Git origin per fixture, supplies fake `gh repo view` and `gh pr view` (both old and new field lists) and sends command strings as data only. Never execute a printed command. Missing policies block the full check. `scripts/gate.sh` runs the portable Rust part through normal workspace tests, not the external checks.

## What the result means

- Exit 0 requires switched Python, shell and Pi paths with zero discrepancies. Exit 3 means **not switched**, not a pass. Exit 1 means a mismatch or failed check. Exit 2 with `harness fault` means a side always allowed or always denied. Check the switch, shfmt and checkout registration before interpreting policy results.
- `crates/docket-core/src/question/tests/approval.rs` explores the real machine breadth first. For each valid draft it exhausts reachable (status, current answer, membership of two prefix-related URLs) combinations with both roles and all action variants. It checks refusals, effects on answer and evidence, replay and `approves` before pruning repeated states. Written “no” or “accept” is not acceptance. Direct withdrawal of an answered card is refused; reopen clears approval and permits withdrawal or a new answer. A valid pull subject is always evidence. Legacy ticket evidence can name both URLs.
- This is closure over a finite projection, not a proof for arbitrary bytes. Options, ask and title are fixed; picks, writes and evidence additions have representative values. Omitted timestamps, valid history prefixes, evidence order, duplicates and unrelated paths must not affect future decisions. Inspect this assumption after changes. No scheduling, filesystem races, delivery, GUI, GitHub or check-to-merge interval is modeled.
- The batch oracle reads generated Markdown with `Questions::list` and calls `approves`. Legacy guards must agree; switched guards must refuse every question-only case. Add `--previous /absolute/path/to/old/docket` to compare `question show` and `ls` JSON byte for byte and check rejection of the old CLI shape by switched guards.
- `reader_matrix` supplies the expected reader modes. The harness calls Python `require_approval` with a pin, feeds JSON to the shell wrapper and calls Pi `check` with the same hooks. It checks real CLI verdicts in scratch repos, watch refusal at target resolution, duplicate pins, empty `gh` failures and a simulated push after check (model the server’s pin comparison, then retry the guards at both pins). Pi delegates to the supplied hooks; this does not run the skills closeout command. `files()` names ticket cases by kind, zero-based history and evidence indexes; `pull` replaces the evidence index for pull subjects. `commands()` samples literal forms against neither, either and both approvals. Require all invocations in a sequence to be covered; conservative command denials are counted separately. This does not prove shell parsing or repository resolution.
- The closure checks generic, headless answers against both open and merged pulls. `approval_head_table` separately checks head-bound replay, moved heads and reopening. File controls include `same-head`, `moved-head`, `short-head`, `legacy` and a headless CLI acceptance. Old URL-only guards must fail the comparison; do not waive those discrepancies.
- The machine checks a role, not identity. The CLI probe demonstrates that `--owner` is an assertion. Window APIs supply it internally. Replay trusts consistent files; neither human intent nor authorship is authenticated.

## Review and maintain

Sync: docket `ef4412100a67f01591d664a8adebcd3f123a2ff4`; hooks `6288f30612ddc7ecf82e7392dbaebb19829c0ee1`; guard `88af1fb7966c221837c4541ff8b7aa72f90d1299`.

1. Diff from those commits. Check `crates/docket-fsm/src/lib.rs` (`TABLE`, `step`), `crates/docket-core/src/question.rs` (machine, `accepted`), `question/record.rs` (`event`, `create`, `apply`, `validate`, `decode`, `approves`), `forge.rs` (`pull_identity`), `question/store.rs` (list, publication and owner entry points), `crates/docket-cli/src/question.rs` and `question/{answer,ls,reopen}.rs`. Check external `merge-approval.py` (checkout, target, checker, require_approval), `block-dangerous-shell.sh` dispatch and guard `index.ts` (`check`). Look for new writers too.
2. A panic or discrepancy is a failure. Replay the named history or file case as data. Check the stated transition, argv and repository assumptions first. If reachable, report the bug; do not bless current failures. An invalid setup or unrun comparison is blocked, not a pass.
3. Update the projection, expected edges and corpus for intended changes only. Run again. In a clean scratch change replace exact evidence equality in `approves` with prefix matching. The command must fail on 420 versus 42. Drop only that edit and rerun. Record results and bounds; advance sync only after checking correspondence. Use `/maintain-formal-verification-skill` for intervening changes.
