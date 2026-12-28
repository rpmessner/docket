# Brief: docket-n0r.18

## This build
- Ticket: docket-n0r.18
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.18-records-approve on fix/docket-n0r.18-records-approve
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.18-records-approve
- Base: 5147a8d6492cb21d91028c12e933b669b0d3845c
- Report: ~/dev/utils/docket/builds/docket-n0r.18/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.18: the owner's Approve counts on a planning pull request with no build log. Today `review_skipped` refuses #643 because its cached records branch has no `builds/docket-1d6/loop.md`, and a missing path is treated as unreadable.


## Read first
- `AGENTS.md`; `docket show docket-n0r.18` (the cause is in Details) and `docket show docket-n0r.14` in `~/dev/utils/docket`.
- `crates/docket-core/src/pull/review_skip.rs` (`read`, `judge`), `crates/docket-core/src/pull/merge_types.rs` (`local_record`, `records_copy`, `blob`), and `review_skipped` in `crates/docket-core/src/pull/receipt/store.rs`.
- Tests in `crates/docket-cli/tests/receipt.rs` around `a_review_skipped_as_risky_refuses_when_review_applies_at_the_pull_request`.


## Tickets
docket-n0r.18

## Skills
- `tdd`: a records ref without `builds/<id>/loop.md` and no local loop → `Skip::Settled`, and the pull reads `owner_approved` once approved. This test fails first.
- Still refused: a records ref whose `loop.md` entry is a symlink or not a blob; a log with a stage line that won't parse; a log that records the risky review skip when review applies.
- Check every other caller of `records_copy` and `blob`, for example the merge-type reads in `merge_types.rs`. Whichever way absence is told apart from malformed, keep each caller's meaning, and say what each one does in the report.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Absence of the path in the cached ref is "no record", the same as no ref at all. An entry that exists but isn't a regular blob still refuses.
- The review-skip rule from docket-n0r.14 is unchanged.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Run the verify-merge checks (`.agents/skills/verify-merge`), because this is a merge guard.
- Running siblings: docket-boo.2, docket-n0r.10, docket-n0r.16, docket-nwi.67, docket-euh.1 (design). None touches these files, as far as I know.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and were seen failing first.
- From the main checkout after building, `./target/debug/docket pull show https://github.com/rpmessner/docket/pull/643 --json`, run from your worktree's binary against the main checkout, no longer says `review_skipped`. Quote the output.
- Final gates, recorded from the main checkout, in this order:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.18 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'`
- Report with `## Review notes`. Send `[docket-n0r.18 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.18 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.18-records-approve. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
