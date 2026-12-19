# docket-0hl report: verify-merge Sync line

## What changed
- `.agents/skills/verify-merge/SKILL.md`:
  - The Sync line moves to docket `eef7354c`, hooks `5d951ed` (dotfiles HEAD) and guard `154e6c9` (skills).
  - Step 1's review list now names `pull/rules.rs` (`Rules::resolve`, `allows_target`), `docket-owner.py` and the guard's `checkDestination`/`check-file.py`. Both wrappers run `docket-owner.py` before the merge check on every command, so the old list left part of the merge path out.
- No projection, corpus or expected-edge changes. None of the intervening changes was intended to change a merge verdict, and none did.

Commits: `5fbea850` (sync and review list), `0758d953` (docket sync set to eef7354c), plus merges of the integration branch (`0b718c59`, `872f2da5`, `cac36c47`). Final HEAD is `cac36c47581458b7dabdb18e880313c11684aba1`, which contains integration tip `5cf1ebd3`.

## Correspondence checked (every intervening change)
**Hooks, a89237c..5d951ed.** `merge-approval.py` and `block-dangerous-shell.sh` are unchanged. All the changes are in `docket-owner.py` and its tests:
- `2a7b36b`, `0800101`, `8bbdb40`, `809f621` (dot-vu4): the built-in list grows, and a short live inventory is now topped up with the built-in list instead of failing the query. The result is equal to or stricter than before.
- `3af87ea`: a test only. The merge guard passes a v2 signed verdict through unchanged, the same as docket's `paired_v2_receipt...` test.
- `07b53a9` (dot-xpw): accepts the `legacy_git_common`/`owner_records` inventory shape. Docket at HEAD still emits the old key set, so the harness exercises the old path.
- `af09ecf` (dot-9iw): adds `docket/work-branch` and the `work-branch` owner command. This is the guard side of a03's new owner writer, and the Rules resolution that verify-merge models depends on that writer.
- `71ed0df`, `4497d1d` (dot-mvx): longer timeouts for `guard paths` (4s) and a shared shfmt deadline (3s). A failure still refuses.

**Guard, 4f8724c..154e6c9 (identical at 5bf0c99).** `index.ts` is unchanged. Changes are in `check-file.py` and `live.py`:
- `cd43a3e`, `cbb0104` (sk-em2): refuse writes to `docket/records`, with approvals there keeping the approval refusal.
- `ce8a724`, `d016fd9`, `f5944fb` (sk-d4n): refuse removing or moving a folder that holds the stores, and treat trash like rm.

None of these touch a merge command's path to a verdict. The harness shows it end to end through both wrappers.

**Docket, 0ffa5fe..5cf1ebd, listed files.**
- nu9 (work-branch rules: `rules.rs`, `recorded.rs`, `store.rs`, `pull.rs`, `receipt.rs`, `linked_merge.rs`) was already maintained and weakening-tested by nu9 (its report, line 76).
- Other changes:
  - `fd9741f9`: `try_lock` becomes a bounded `lock_within`, the same check under the lock.
  - `forge.rs`: `pull_tickets` and `endpoint` serve display and images only (stalled, board, pulls and images callers).
  - `delivery.rs` (8cn/8pu/j7g/e65): notice delivery and journaling. It writes no answers or approvals.
  - `design.rs`: the picture limit constant.
  - a68ab306 and 5cf1ebd3 touch no reviewed path. `holds.rs` gains a read-only `ticket_holds`.

## Evidence (`builds/docket-0hl/evidence/`)
- `verify-merge.txt` is the clean run against hooks 5d951ed and guard 154e6c9 (5bf0c99 has the same guard). Exit 0, with:
  - `linked model: 10080 states (386 approve), 0 mismatches`
  - `docket: 51 receipt cases, 0 mismatches`
  - Python, shell and Pi all `switched`
  - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`

  Earlier runs against hooks 64e87c5 and against 5d951ed gave the same result. The unittest suite passes (3 tests).
- `verify-merge-previous.txt` is the `--previous` run with a docket built from 0ffa5fe:
  - `question show: identical (519 bytes)` and `question ls: identical (521 bytes)`.
  - It then exits 1 with `new guard accepted old CLI shape`. That check assumes a pre-receipt binary, and 0ffa5fe already has receipts, so the guards correctly accept it. This is a misuse of the option, not a discrepancy. Only the question JSON comparison applies here.
- Prefix weakening (step 3, legacy exact evidence): I changed `Question::accepted_pull` to `pull_request.starts_with(item)`.
  - `weaken-prefix-lib.txt`: `approval_head_table` and `merge_approval_closure` FAILED on `.../pull/420` with evidence `.../pull/42`.
  - `weaken-prefix-script.txt`: verify-merge.py exits 1 at `question::tests`.
  - I reverted the edit and the worktree was clean before the final runs.
  - I did not rerun the other step-3 weakenings. The only reviewed docket code they target that changed is nu9's, and nu9 ran them all.
- Final gate (`gate.txt`) for `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`: `check_gate docket-0hl: ok`, `gates chore/docket-0hl-verify-merge-sync: ok` at HEAD `cac36c47`.

## Review (diff against a54f77f3)
- **Standards:** documentation only, in the existing format. The text guard and lint floor pass in the gate. No findings.
- **Spec:** the Sync line advanced only after the review above, the clean run and the prefix check. The Sync names commits that were checked:
  - docket eef7354c: later tips change no reviewed path.
  - hooks 5d951ed: the dotfiles HEAD the harness ran against.
  - guard 154e6c9: the guard is identical through 5bf0c99.

  No findings.
- **Risk:** none. No persistence, wire format or API changes.

## Open findings (dotfiles/skills, read-only here; not verified)
1. **Possible guard gap: `mv -t` with an ancestor folder.** In `check-file.py`, `removed()` treats `mv` sources as `args[1:-1]`. For `mv -t DEST DIR`, the last operand `DIR` is the real source and gets only `protect()`, not `holds_store()`. So `mv -t /tmp/x ~/.local/share/docket` (a folder that holds the records and approvals stores) may pass `check-file.py`. `mv --target-directory=DEST DIR` likely has the same gap. I don't know whether `docket-owner.py`'s shell analysis catches it.

   I tried to probe it by sending the command strings as data to `check-file.py`, but pi-jev-eye blocked that bash command ("Destructive actions require explicit user confirmation.", because the case text contains `rm -rf`). I did not route around the block. This is a hypothesis from reading the code, for a skills ticket if you want one.
2. **Workflow gotcha.** In this worktree, `git -C ~/dev/utils/verifysync merge ...` failed three times with `index.lock: File exists` (no lock remained afterwards). `cd ~/dev/utils/verifysync && git merge ...` worked every time. `git -C ... commit` succeeded. Cause unknown.

## Remaining work
None for this ticket. Discovered work: finding 1 is a candidate skills ticket.

## Child sessions
None started; there are no terminals to remove.
