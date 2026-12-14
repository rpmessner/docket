# docket-n19 — merge approval comparison restored

Commit `33a6bd098b06587db8dd802873acb05463ad1faf` on `fix/docket-n19-verify-merge-harness`, based on `ef4412100a67f01591d664a8adebcd3f123a2ff4`. Only `.agents/skills/verify-merge/` changed.

## Diagnosis and evidence

The original invocation exited 1 with 573 discrepancies. `merge-approval.py` is now a library: executing it as a script ran no check. The switch was already present. The wrapper takes stdin and passes it internally on fd 3. In the approved `first` fixture its response went from `Cannot parse command` (scratch PATH lacked shfmt), to `Could not read configured checkouts` after adding shfmt, to exit 0 with one configured checkout and matching Git origin. Pi calls that same wrapper.

The harness now calls `require_approval` for the 437 file sets, and always checks the wrapper and Pi on all 573 inputs. Each fixture has its own XDG config in temporary HOME. No command under test executes. Updated the skill invocation, ownership, timing and pins (hooks `6288f30612ddc7ecf82e7392dbaebb19829c0ee1`, Pi `88af1fb7966c221837c4541ff8b7aa72f90d1299`).

The documented external run exited 0. Rust question tests: 11 passed. `437 file sets (12 approve, 201 invalid), 136 command checks (0 conservative denials); 0 discrepancies`.

`python3 -B -m unittest discover -s .agents/skills/verify-merge`: 2 passed. Constant allow and deny on each side yield a named harness fault, exit 2, no discrepancy list. Wrapper-only disagreement yields exit 1. Main checkout `docket check` valid, no errors.

## Review against ef441210

- Standards: scoped changes, diff check clean. No outstanding findings.
- Spec: fixed the old conditional wrapper check that could hide a wrapper-only difference; regression tested. No open findings.
- Risk: fixture config is private per checkout. Pi sets XDG config in its isolated Node process before each synchronous check. No changes to persistence, shared config, APIs or guards. No open findings. This checks the sampled commands, not arbitrary shell syntax or live GitHub.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Rust result totals: 494 passed, 0 failed, 0 ignored. Tail:

```text
text guard ok (496 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.262s

OK
```

No remaining build work. Coordinator owns publication and closure. The pre-existing untracked ticket in this worktree was left untouched. No scratch terminals or windows. No owner Try it needed.
