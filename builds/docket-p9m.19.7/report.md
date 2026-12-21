# docket-p9m.19.7: join verified launches to pull pins

## What changed

`scripts/collision_report.py` joins the launcher-verified stage and the publication stage in `builds/*/loop.md` to later pins for the same canonical pull URL. It records the head, target branch, base SHA, and timestamps in the report. `head_local` and `base_local` check the named commits in the project checkout at report time, without fetching. A retired build that never published is separate from an active build with no publication by the cutoff, a published build missing a usable pin, and a collision miss.

The normal Docket window pull refresh records changes in head, target branch, or base SHA under `$XDG_DATA_HOME/docket/pull-observations/<owner>/<repo>/<number>.jsonl`. It does not wait for a capacity read. This history is evidence only. Dispatch's loop remains the record of launch and publication. Grants, rank, merge policy, approval records, and screens are unchanged.

**Dispatch contract:** Add an optional `pull_pin` to the existing `publish` → `merge-approval` stage entry:

```json
{"pull_pin":{"pull":"https://github.com/owner/repo/pull/123","head":"<full head SHA>","target":"<base branch name>","base":"<full base SHA>"}}
```

Keep the stage's `at` and `evidence: "URL at SHA"`. `pull` and `head` must agree with `evidence`. The pin must come from successful publication, not a later lookup of a different head. The report leaves older publication bases unknown. A later window pin can supply a trial input without filling in the historical publication base.

## Evidence

- `nice -n 19 timeout 600 python3 -m unittest discover -s scripts -p test_collision_report.py`: 12 passed. The published-then-moved fixture first failed with zero joined launches. The retired fixture first failed because it had no distinct `never_published` status. The lapsed-grant fixture also failed before the fix. The passing CLI fixture reads a damaged and a valid observation from disk, selects the moved head on the pilot target, runs Git's trial merge, yields `conflict_after_blocker`, and leaves the source Git object directory unchanged.
- `cargo test -p docket-core -p docket-window --locked --lib records_pin_changes`: 2 passed. The recorder fixture checks base-only changes, unchanged reads, a return to an earlier pin, stale timestamps, invalid refs, and fork or foreign pulls. The headless window fixture feeds the real refresh two GitHub responses and verifies the persisted pins without a wait-history file. Both used nice and three jobs and test threads.
- Read-only dry run on Docket from `2026-12-20T20:28:10Z` to `2026-12-20T23:10:00Z`: 13 launch records with unknown publication bases, 16 not published by cutoff, and no malformed loop records. The three sampled pairs used #474's later **legacy capacity roster** pin: two `clean_after_blocker` and one `blocker_already_conflicts_with_tip`. The installed window had not recorded any new pull observations. This is a check of historical compatibility, not evidence for enforcement.
- Main-checkout `docket check`: valid, no errors, 14 existing warnings. `git diff --check` against the brief base passed.

## Review notes

- **Standards:** No open Critical or Important findings. The first gate and focused lint recheck found untyped fixture JSON, `Result::ok`, a redundant clone, and a refresh method above the line limit. Fixed with typed fixtures and a small recording function. Reviewed from `40833877` and checked this build's changes separately from the stacked parent at `62573800`. No suppression added.
- **Spec:** No open Critical or Important findings for this slice. The join uses the loop's publication URL, never substitutes another pull on a similar ticket branch, and does not let a lapsed grant borrow a later launch. Older publish entries keep their original head and unknown base. Dispatch's companion writer was routed separately; its shape is verified here with the report fixture, not a live publish.
- **Risk:** No open Critical or Important findings. The window test proves the recorder runs without capacity and writes only pull observations (proof level 4). The report's Git fixture proves trials do not change source objects (level 4). The refresh can only record pins it sees; changes between polls or while the window is closed can be missing. No preview, browser, live publish, or production window was used.

## Commits and gate

This branch is stacked on **#470** via merge commit `62573800` and must merge after #470. The cached integration tip was still `40833877`, already an ancestor of the gated head. Per coordinator, merge the integration tip after #470 lands and rerun the gate for that new head.

Build commits: `2b769bbf` (pin recorder), `b374c5e6` (report join), `15d3cca9` (lapsed grants), `aae7127b` (lint fixes). Passing head: `aae7127b00d9e733cb846cfe28464661d6446e6a`.

From the main checkout:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.7 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `builds/docket-p9m.19.7/gates.json` records exit 0 at the passing head. Herdr terminal `t537` exited 0:

```text
check_gate docket-p9m.19.7: ok
gates feat/docket-p9m.19.7-launch-join: ok
```

No interactive test sessions or scratch windows. All command terminals have exited: `t527`, `t52k`, `t52x`, `t530`, `t533`, `t535`, `t537`. Nothing was pushed.
