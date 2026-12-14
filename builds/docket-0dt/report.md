# docket-0dt — owner-set build limit

Branch `fix/docket-0dt-build-limit`, checkout `/home/rpmessner/dev/utils/docket-buildlimit`. Commits `d47f68084a767144491f2d61ec93a90e6608ed7c` and `55f790258b1c34f874894c32911b16a327dd01cb`. Merge of `origin/feat/docket-dnc.37.3-split-desk` reported already up to date (ef44121). No publication. Main ticket claimed; the pre-existing worktree ticket edit is untouched and not committed.

## Try it

From the checkout, run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked pickup_rows`. The offscreen GPUI fixture uses fake tickets and Herdr. It checks the amber **Set build limit · 1 running** control, opens the existing editor, and verifies the Go notice at 658 and 1198. Compare `target/pair-658.png` and `target/pair-1198.png` (before left, after right). Full captures: `target/{before,final}/pk-{658,1198}.png`. Collect before retiring the worktree. No browser, preview service, database, walkthrough or video applies. No scratch terminals or desktop windows opened; the lone docket PID used the normal runtime directory. No owner settings changed.

After installation, when unset, click **Set build limit** at the bottom of the window. Global + chooses one; further clicks add slots. Zero pauses dispatch. Clear returns to unset. With unclaimed approved work and room under the repo cap, Go says why work is waiting. Check `docket capacity --json` before launching, then recheck after each launch.

## JSON handoff for skills

- `limit: null` remains null. Without a global number, `status` is now `"global limit unset"` instead of `"no limit configured"`, repo-only `"available"`/`"limit reached"`, or `"running count unknown"` if Herdr is unavailable. `remaining` is always null in that state (formerly numeric with a repo cap); `next` is always `[]`. A null remaining never grants slots.
- Configured: `status` remains `"available"` with positive remaining, `"limit reached"` with zero, or `"running count unknown"` with null remaining and no next IDs. Zero is a real limit. `running`, `ids`, `repo_running`, `excluded` remain null on unavailable Herdr.
- `ids` now lists distinct first valid ticket IDs in observation order. `running` counts those IDs; `repo_running` counts distinct primary IDs for builds with any member in the repo. Repeated primary IDs can therefore increase configured `remaining` and change `next`. Grouped tickets still share one slot. `repo_limit`, exclusion counts and `ready --go` semantics unchanged. No keys removed or added to capacity JSON. README has the full example.
- Main `check --json` adds `Global build limit unset. The owner can set it in Builds.` to `warnings` when unset; validity is unaffected. Config read errors warn separately. No linked-checkout limit warning.

## Verification and review against ef4412100a67f01591d664a8adebcd3f123a2ff4

**Standards:** First gate found two functions above 100 lines. Extracted empty-state rendering and the prompt check, then reran the gate. No exceptions or protected edits. No outstanding findings.

**Spec:** CLI tests initially observed the old status, duplicate count 3 instead of 2, and absent check warning. Rendered test initially missed the new button; the added notice also moved a held row below the fold, so the test scrolls before selecting it. Focused CLI suite and five focused window tests passed. Inspected both pairs. Main `docket check` valid, no errors. Commit hook reported unrelated backlog/Go warnings in this checkout. No outstanding in-scope findings.

**Risk:** Fake snapshots verify repo-only limits cannot grant slots, duplicate IDs consume one, grouped tickets still build together, and ready work stays visible. Existing config preservation and linked checkout tests passed. No persistence changes. Capacity is still a snapshot, not a reservation. Scratch exclusion belongs to docket-cl2; none of these tests depends on it. Reconcile the nearby capacity.rs snapshot hunk when integrating cl2. External dispatch policy and resource limits remain coordinator work; suggest low priority, capped compiler jobs and test threads, and one heavy suite at a time in the protected gate and dispatch brief. No open Critical or Important findings in this scope.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output `target/gate2.log`. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (496 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.283s

OK
```
