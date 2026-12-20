# docket-xg4.25: Inline labels

All projects now shows one Refresh with the oldest successful read. Waiting pull requests come first, oldest first across projects. Sent-back cards follow under thin repo rules. The queue uses the per-repo decision card with a neutral repo chip after the branch. Approval, Send back, pictures, and Chat use the card's checkout. The per-repo screen and approval rules did not change.

Branch: `feat/docket-xg4.25-pr-queue`. Commits: `e7baaa4566e026e83507823f7e1af0a83c97afef` and `a7c9d095081701fb6e0f6a0f7a07e909dbdbad54`. The coordinator confirmed the integration tip was the brief's base. It is already an ancestor of the branch. No push, PR, merge, or installation.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc a7c9d095081701fb6e0f6a0f7a07e909dbdbad54

| Native comparison | Before | After |
|---|---|---|
| 1198 × 1280 | [Before](evidence/compare/queue-1198/before.png) | [After](evidence/compare/queue-1198/after.png) |
| 658 × 1280 | [Before](evidence/compare/queue-658/before.png) | [After](evidence/compare/queue-658/after.png) |

Both after captures show kiln #42 before harbor #17, then the harbor and kiln sent-back groups. I compared them with the approved Inline labels captures. Hierarchy and density match: the waiting count leads, and the thin headings are closer to their own cards than to the previous group. Typography and color match the approved dark captures. Conflicts and Mergeable have text and icons. Refresh and the card actions retain their pictured button faces. The duplicate repo name and the space under each action note match the pick. The capture dates and ages differ because the fixture uses the clock; the Pairing button is present at the integration tip. No brand tokens to compare. No comparative light-theme capture.

The rendered queue test failed on the tip: the older blocker and the first repo group both appeared after their younger counterparts. It passed after the change at both widths. Refresh, pictures, and chat state also failed before their respective changes and passed after them. The picture test includes a long branch and checks that the repo chip stays inside the card.

The focused window run on the final commit passed 14 tests (`cargo test --locked -p docket-window all_projects`). The full window run before the lint fix passed 911 tests. Two repos share PR #7 in the decision tests: Approve and Send back write the record for the clicked repo only, and the picture test opens that repo's image. These tests use temporary checkouts and stub GitHub and Herdr. They do not deliver anything to a live coordinator.

## Review notes

- Standards: the first gate caught an oversized renderer and debug formatting in the card ID. `a7c9d095` splits the recorded queue renderer and gives the card a path-backed ID. No lint suppression or new state machine. No open Critical or Important findings.
- Spec: the captures and tests cover the approved pictures. The older non-queue sections keep their existing rendering. No open Critical or Important findings in the pictured scope.
- Risk: actions use the exact checkout and PR, and the existing current-head and decision guards still apply. The two-repo click tests read the approval and send-back records back from disk. No changes to record formats, wire formats, or shared configuration. No open Critical or Important findings.

## Open list outside the pictures

- No new All projects right-click menu, repo-named approval confirmation, or ticket-navigation action. The existing per-repo ticket reference and copy control are present on the shared card.
- The existing check renderer still omits passed checks and some pending checks. The existing zero-count wording, approved rows, stacks, Managed on GitHub, and Other target branches stay on their previous paths. Retryable send-backs still count as waiting when their existing decision calls for a retry.
- `docket-xg4.37` overlaps on the All projects `Ready` to `Mergeable` label. This queue now gets `Mergeable` from the shared card. This build did not touch the rest of that ticket. `docket-xg4.35` owns shared card spacing.

## Final gate

Run from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.25 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The runner executed the gate in `~/dev/utils/prqueue` and exited 0. [`gates.json`](gates.json) records the exact command and passing HEAD `a7c9d095081701fb6e0f6a0f7a07e909dbdbad54`.

```text
check_gate docket-xg4.25: ok
gates feat/docket-xg4.25-pr-queue: ok
```

`git diff --check 9d4c274f...HEAD` passed. Main-checkout `docket check` reported `valid: true` with existing ticket warnings. The branch is clean.

## Try it

This is a native GPUI window. Docket is not registered in `devserve`, and the brief calls for no browser check. There is no preview unit, URL, database, walkthrough JSON, or video. No scratch window remains open.

To reproduce the narrow capture with fictional kiln and harbor repos, run this from `~/dev/utils/prqueue`. The fixture starts and stops its own private Wayland compositor and does not touch your running Docket window:

```sh
git show c97786a81378056e268ef717fb1ef3a68b03233e:scripts/prototype-all-pulls.py |
  python3 - current 658 /tmp/docket-xg4.25.png --binary target/debug/docket
```

Open `/tmp/docket-xg4.25.png`. Expect one Refresh, kiln #42 above harbor #17, then the two sent-back groups. For an interactive check after the coordinator relaunches this build, open **All projects → Pull requests** and click **Refresh**. The oldest read should update when all listed repos finish.

No child pi sessions. All scratch command terminals exited, including final gate `t3qc`.
