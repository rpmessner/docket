# docket-p9m.22 build report

## What changed

Review desk → Pull requests now shows `N waiting · M open on GitHub`. The waiting rows still come first. They use the existing clickable rows rather than the prototype's full approval cards. Approve stays in the reader.

Below the waiting rows, **Other target branches** shows off-target, stacked, and release pulls. **Managed on GitHub** shows unrecorded, approved, and confirmed sent-back pulls. Each compact card shows its title, head branch, actual target, reason, and **Open on GitHub**. Neither group offers Approve or Record. The general decision list, Needs you count, and approval rules are unchanged.

## Evidence

- The route test first failed at `missing Other target branches (1)`. After the groups were added, the count test failed at `missing 2 waiting · 4 open on GitHub`. Both passed after their respective fixes. The four final route tests passed, including both GitHub button destinations, Approve in the waiting pull's reader, the count with the groups below the fold, and the additional nonwaiting states.
- `cargo test -p docket-window --lib --locked --offline input_tests::needs_you` passed all 26 tests before the final fixture-only adjustment. The forge boundary test and all four new route tests passed again after that adjustment.
- `evidence/manifest.json` lists the 1198 dark and 658 light before/after crops. Private headless Sway rendered the real Pull requests queue with the design round's fictional Atlas pulls. `after-long.png` shows `38 waiting · 40 open on GitHub` before either group scrolls into view. `after-states.png` shows stacked, release, approved, and sent-back pulls together. No owner window or live repository data was used.
- The before capture used the window sources at `7db0b7b17d5e899adfb210d94a813d7c285d6ae9`. The cached main merge changed the CLI, tickets, and build documents only. I checked that the window and its workspace dependencies were identical to the final base. The last test-fixture commit produces the same Atlas URLs through the forge helper and changes no rendering code.
- `docket check` returned `valid: true` with existing ticket warnings.

## Try it

After the updated native window is running, select a project that has an unrecorded or off-target open pull. In **Review desk**, switch the queue to **Pull requests**. Check that the header counts the pull, its card names the real target and reason, and **Open on GitHub** points to that pull. Open a waiting row to see the existing Approve action in its reader.

No preview unit, URL, database, walkthrough JSON, or video applies to this native build. The fictional data is seeded by `crates/docket-window/src/pulls/tests/open_pulls.rs`. The capture helpers are in the worktree at `.pi/capture-open-pulls.py` and `.pi/open_pulls_capture.rs`. All scratch compositors and fixture windows stopped. No test agents were launched.

## Review notes

- **Standards.** No open Critical or Important findings. Extracted the pull listing details from `needs_you_body` to satisfy the length lint. Replaced untyped JSON and moved fixture URL construction through the established forge helper after the first gate's `host_protocol_stays_in_forge` failure. No protected files or lint exceptions changed.
- **Spec.** No open findings within the view scope. The new groups, count, and actual branches match the chosen layout; the existing reader interaction accounts for the difference from the prototype. At both captured widths, the group labels sit directly above their cards and the outlined GitHub buttons stay distinct from the waiting rows. The long-list test confirms the count does not scroll away with the cards.
- **Risk.** Window presentation only. No changes to forge fetching, merge policy, saved approvals, public APIs, wire formats, or concurrency. The existing forge limit of 1,000 open rows per project still applies; the header counts the loaded rows. No live check of #416, no macOS run, and no OS browser handoff check. The route tests verified both URLs through the app's external-link dispatch seam.

## Final gate

Passing HEAD `951eab3c28497ca4c7e1c0a1e422f2cbda08d01e`, based on cached `origin/main` `3357f7ebe29c6ac73166ee125180968cb61484cd`. The worktree is clean. Commits: `2be12981` (window and tests), `6e5a9c9a` (merge cached main), and `951eab3c` (test fixture boundary).

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.22 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-p9m.22: ok
gates feat/docket-p9m.22-open-prs: ok
```

The recorded command list contains `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` only, with exit `0` in `gates.json`. The unsuccessful first run is in `gate-fail-1.log`. No build work remains. Publication and the separate coordinator process change are out of this build.
