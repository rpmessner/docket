# docket-n0r.16 — Settings History merge round

## Summary

Merged main at `5147a8d6492cb21d91028c12e933b669b0d3845c` into the Install branch. The conflict was in the step list. The Install row keeps its choices and no-command state, and the list keeps main's rule of showing saved values when a preview is stale. I also updated the test fixture to use the error field from main. Nothing was pushed.

## Try it

In the candidate Docket window, open **Projects → gear → After the merge → Install** for a project with a committed install command. From **Always**, choose **Only for risky changes** and click **Preview and save**. Expect `Install: Always → Only for risky changes`. Click **Save** and run `docket settings show --json` in the project checkout; the Install value should be `risky`. **Use this** restores **Always** in the draft. A project with no install command shows an explanation instead of choices.

Candidate binary: `/var/tmp/docket-n0r.16-install-setting/docket-after`. This is a native window; there is no browser preview, database, or walkthrough recording. No scratch window remains open.

## Evidence

- `cargo test -p docket-window --locked settings`: 32 passed, including the Install tests first seen red in round 2 and the History restore and recovery tests.
- Private headless Sway: the native Save and template-reset checks read back `risky` and `always` through the CLI. The numeric choice key made no edit on the no-command pane.
- The four before/after pairs and `manifest.json` are in `~/dev/utils/docket/builds/docket-n0r.16/evidence/`. All eight fresh captures match the approved images pixel for pixel: 1600×795 for light, 800×745 for dark, with the full header and History in frame. All data is made up.
- `docket check` in the main checkout reported no errors and existing claim warnings.

Captured: 5147a8d6492cb21d91028c12e933b669b0d3845c c71a656e47ec39953764979056a6f6cb41d6e50d

## Review notes

- **Standards:** Resolved the conflict by feeding the same saved-or-draft values into both the row label and badge. The first focused compile caught a stale fixture field; updated it and reran. No new machinery or lint exceptions.
- **Spec:** All four approved states match, including **All steps** at 800px. The existing preview, History, shared header count, and dark amber examples are unchanged. No open findings.
- **Risk:** The merge leaves the same settings store and install policy in place. Install persists through the existing Save path, verified in the native window and CLI. No actual installation or settings activation was tested.
- **Discovered flake:** `scripts/test_collision_report.py:211`, `ReportTest.test_trial_uses_later_head_when_the_published_pull_moves_to_the_pilot_target`. The `.git/objects` lists differed only by the disappearance of `maintenance.lock`. Full failure: `~/dev/utils/docket/builds/docket-n0r.16/gate-fail-1.log`. The focused test passed when run from `scripts/`, and the unchanged full gate passed on retry. No collision-report code or tests were changed.

## Commit and final gate

Merge commit and passing HEAD: `c71a656e47ec39953764979056a6f6cb41d6e50d`. Its parents are PR head `c20c1d3219989d4ea223f0677c3fd4cd87d8f525` and main `5147a8d6492cb21d91028c12e933b669b0d3845c`. Worktree clean; no remaining build work.

Recorded from the main checkout with this one gate:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.16 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t9rk` exited 0. `~/dev/utils/docket/builds/docket-n0r.16/gates.json` pins the base and head above. Final output:

```text
check_gate docket-n0r.16: ok
gates feat/docket-n0r.16-install-setting: ok
```

Rust workspace tests took 685s, script tests 30s, and the total was 2,036s including slot wait. Scratch terminals `t9p3`, `t9p4`, `t9p7`, `t9pd`, and `t9rk` exited. No interactive test agents were started.
