---
name: verify-merge
description: Check merge approval when changing question transitions, owner roles, evidence, record replay, question JSON or merge command policy.
---

# Verify merge approval

For each merge invocation, require one identified pull and a current, owner-accepted `confirm` in `answered` whose evidence contains its exact URL (decisions 18–21 in `docs/specs/docket.md`). Otherwise an unrelated or revoked answer can authorize a merge.

From the checkout root, with trusted local copies of both policies:

```sh
python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

Tested with Rust 1.100.1 and Cargo.lock, Python 3.14.10, Node 26.13.1 (native TypeScript), Git 2.56.1, Bash and jq 1.8.2. Use the actual paths if different. The script builds the CLI without the window, enables enforcement in a temporary HOME, supplies a fake `gh repo view`, and sends command strings as data only. Never execute a printed command. Missing policies block the full check. `scripts/gate.sh` runs the portable Rust part through normal workspace tests, not the external checks.

## What the result means

- `crates/docket-core/src/question/tests/approval.rs` explores the real machine breadth first. For each valid draft it exhausts reachable (status, current answer, membership of two prefix-related URLs) combinations with both roles and all action variants. It checks refusals, effects on answer and evidence, replay and `approves` before pruning repeated states. Written “no” or “accept” is not acceptance. Direct withdrawal of an answered card is refused; reopen clears approval and permits withdrawal or a new answer. A valid pull subject is always evidence. Legacy ticket evidence can name both URLs.
- This is closure over a finite projection, not a proof for arbitrary bytes. Options, ask and title are fixed; picks, writes and evidence additions have representative values. Omitted timestamps, valid history prefixes, evidence order, duplicates and unrelated paths must not affect future decisions. Inspect this assumption after changes. No scheduling, filesystem races, delivery, GUI, GitHub or check-to-merge interval is modeled.
- The batch oracle reads generated Markdown with `Questions::list` (any error denies), then calls `approves`. Python and Pi each see the same files via the freshly built `question ls --json`. Pi runs the shell wrapper around the same Python policy, not an independent parser. `files()` names ticket cases by kind, zero-based history and evidence indexes; `pull` replaces the evidence index for pull subjects. `commands()` samples literal forms against neither, either and both approvals. Require all invocations in a sequence to be covered; conservative command denials are counted separately. This does not prove shell parsing or repository resolution.
- The machine checks a role, not identity. The CLI probe demonstrates that `--owner` is an assertion. Window APIs supply it internally. Replay trusts consistent files; neither human intent nor authorship is authenticated.

## Review and maintain

Sync: docket `a1878ac1a19adaeef46f70848f194c5290925d7f`; hooks `c9c6b1dac65a96ecd4d3eb53abac70243462c14e`; guard `4d1c89835687698c84bc884c86f2afcba46433a5`.

1. Diff from those commits. Check `crates/docket-fsm/src/lib.rs` (`TABLE`, `step`), `crates/docket-core/src/question.rs` (machine, `accepted`), `question/record.rs` (`event`, `create`, `apply`, `validate`, `decode`, `approves`), `forge.rs` (`pull_identity`), `question/store.rs` (list, publication and owner entry points), `crates/docket-cli/src/question.rs` and `question/{answer,ls,reopen}.rs`. Check external `merge-approval.py` (target, check, require_approval), `block-dangerous-shell.sh` dispatch and guard `index.ts` (`check`). Look for new writers too.
2. A panic or discrepancy is a failure. Replay the named history or file case as data. Check the stated transition, argv and repository assumptions first. If reachable, report the bug; do not bless current failures. An invalid setup or unrun comparison is blocked, not a pass.
3. Update the projection, expected edges and corpus for intended changes only. Run again. In a clean scratch change replace exact evidence equality in `approves` with prefix matching. The command must fail on 420 versus 42. Drop only that edit and rerun. Record results and bounds; advance sync only after checking correspondence. Use `/maintain-formal-verification-skill` for intervening changes.
