# docket-1ph.13 — round 2 partial: gate blocked by task limits

Merged cached `origin/main` (`a515236565aa4e19d0a5eee2fd3be231c02a3e42`, PR 506) into the build branch without conflicts. It already pointed at the requested commit, so no fetch was needed. Merge and tested HEAD: `737f3e851bbfbc20637ac7fab0f1ed2d69810d7e`. No change to `crates/docket-window` from the merge. The original red evidence is in `report.md`.

## Evidence

- Focused command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib -- issue_chat machines::focus::paired`. All 11 passed after the merge (`t6ct`) and again after the failed gate (`t6f6`).
- `docket check` in the main checkout: valid, no errors, 49 repo-state warnings.
- Gate (`t6cw`), from `~/dev/utils/docket`: `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.13 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. The one-entry command list was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
- Gate output: format and Clippy passed, and `host_protocol_stays_in_forge` passed. The window test suite then ended with 778 passed and 276 failed. Many tests across the suite could not spawn processes or threads (`EAGAIN`, “Resource temporarily unavailable”); the holder cgroup reported `pids.events: max 2050` after the run. The new restricted-PATH test also failed in that run, but passed again in isolation afterward without any code change. No passing gate receipt. Log: `~/dev/utils/docket/builds/docket-1ph.13/gate-fail-3.log`.

## Review notes

- Standards: The accepted window diff is unchanged against the new main tip; `git diff --check`, format, and Clippy passed. No open code findings.
- Spec: The two regressions and existing issue-chat and paired-focus tests passed on the merge commit. Live macOS behavior is still unverified.
- Risk: The full workspace result is not green. Rerun the same gate on this head once task pressure subsides. No change to the gate or test code in this round. Terminals `t6ct`, `t6cw`, and `t6f6` exited; no child agents or scratch windows.

## Try it

After installing this build on `work_mac`, open Docket from the Dock or Finder. With Herdr open, choose **Ask about this** on a question. Herdr should come to the front with that chat selected; Docket should show no focus error or **Retry chat** button. Close Herdr and repeat. Docket should still say “Could not focus the chat. Open Herdr and try again.” No browser preview or recording applies.
