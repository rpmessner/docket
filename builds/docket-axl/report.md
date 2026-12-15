# docket-axl — ready for coordinator review

Branch `fix/docket-axl-hold-on-pull`, HEAD `9db77c6b1e20206b5092e5c8441001f5308ca5a4`. `21984ac` behavior/tests, `ff4c6cc` docs/help, `5d011c8` and `9db77c6` integration merges through `7e7fbd3` (of9). No push, PR or ticket close. No terminals, windows or preview started. The pre-existing untracked ticket in this worktree is untouched.

A canonical GitHub pull URL is a hold target, not an owner step. `hold --list` and `ready --go` expose `waits_on`; pickup is `held`. Owner holds and step instructions/copy refuse pull approval requests with the replacement command and guidance for real tasks. No migration. For oa6: `crates/docket-cli/src/steps.rs:51–61` wraps the existing create call; line 52 is the only new check. For of9: `pull.rs:30,48–52` times the existing lookup and calls hold cleanup only on a matching CLOSED/MERGED response.

**If nobody runs pull show:** the pull wait can go stale. It retains its reason and URL because the queue is offline and neither a receipt nor disappearance from the open list proves closure. No age expiry (only re-scope waits get the one-hour stalled classification). Release, source closure or original Go revocation still end it. Run `docket pull show <url>` after merge/close for automatic retirement in the pull's resolved main checkout. A wait recorded elsewhere needs ordinary release. Failed cleanup is silent and retryable on the next lookup.

## Evidence

Scratch CLI with temporary HOME, fake hc/gh. Red: URL rejected; `approve pull request 12` accepted as owner hold. Green: `pull_hold_names_the_pull_without_a_step_until_merged_or_closed` and `pull_approval_is_not_an_owner_hold_or_step` in `crates/docket-cli/tests/steps.rs`. Focused pickup/pull/questions/steps: 44 passed before of9. Repeated full gate after of9 landed. Main `docket check`: valid, no errors, 32 existing warnings. `git diff --check` clean.

## Standards

Reviewed from `00fe07caac52172bc8091f0d4cc8638d4731b88c` and checked the integrated delta against `7e7fbd3`. No outstanding findings. Typed wait classification, existing TargetClosed retention table and store lock; no new lifecycle states or protected edits.

## Spec

No outstanding findings. Tests cover zero steps, queue URL, no GitHub read in ready, open vs both terminal states, numbered and linked wording, real permission step and unchanged question behavior. Owner approval UI and receipt policy outside this change.

## Risk

Level 4: real CLI tests compare byte-identical JSON and successful exits with and without matching holds, an unrelated hold and a broken hold store, including after the five-key cutover. An older lookup cannot remove a newer hold in the timestamp test; the second scan also checks exact equality under lock. No Critical or Important findings. Older binaries reject URL holds as invalid: upgrade readers before issuing the first URL hold. No live GitHub or desktop interaction.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full log `/tmp/docket-axl-final-gate.log`. 606 Rust test passes including repeated boundary check, zero failed or ignored. CLI tests emitted missing-evidence/recommendation warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (610 tests, 0 expectations)
Ran 10 tests in 0.539s
OK
```

## Remaining coordinator work

Publish and route this exact sentence to dispatch:

When approved work waits only for pull approval, let the open pull request ask for it, use `docket hold <id> --reason <text> --waits-on <pull-request-url>` instead of an owner hold, step or question, and run `docket pull show <pull-request-url>` after merge or close to clear the hold.
