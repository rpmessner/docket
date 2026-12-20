# Build report: docket-xg4.37

The List and epic reader now share one progress display. It counts closed children over all direct children, regardless of the List filter. The Blocked badge appears only when there is at least one open child and every open child is blocked. An empty epic has no meter, and a complete epic has a full meter with no Blocked badge.

Machines and the far-ticket footer say `2 stuck` for two Stuck ledger entries. The Local footer, slot placement, and far-ticket row labels are unchanged. The active All projects PR cards already said Mergeable. The remaining combined-card fallback now uses that word too.

## Evidence

- [Capture manifest](evidence/manifest.json): 20 native PNGs, covering the five changes before and after at 1198 × 900 dark and 658 × 900 light. Both sets use fictional data on private headless Sway displays. Before is `c22fcdb2`; after is `78aff463`. The scratch displays closed, and the only Docket window found on the desktop belonged to the normal user session.
- RED: `cargo test -p docket-window --locked status_followup` failed because the List count, reader progress, and remote Stuck label did not exist. GREEN: `cargo test -p docket-window --locked input_tests::visual_system` passed all 21 tests after the reboot. The PR test protects behavior already present in the integration build, so it does not have a product RED.
- The first full workspace test run exposed an approval-sign regression. `input_tests::list_sign` reproduced `sign.right() < meta.bounds().left()` and `P1 overlapped`. After the fix, `cargo test -p docket-window --locked input_tests::list_sign` passed all 5 tests. The geometry test still checks task badges and now checks that the epic meter sits between the ID or approval mark and the count.
- `docket check` returned valid with no errors. The existing work-branch and ticket warnings remain.

## Review

- Standards: One tally and one renderer for List and reader. The List tallies in one pass before filtering. No lint exceptions, new dependencies, or capture-only code shipped. Fixed the initial Clippy findings and the approval-sign geometry before the passing gate.
- Spec: Verified mixed, all-blocked, empty, and complete epics, plus the same count in both remote summaries. Slot placement and the Local footer count remain separate tickets. No open Critical or Important findings.
- Risk: There are no storage, wire, or public API changes. The rendered tests and native captures verify that the remote footer uses the existing ledger count; the asset does not depend on a live pairing. Live remote transport, screen readers, and forced colors were not checked.
- UX: The title leads, the meter and count read together (Law of Proximity), and `Children:` tells the reader what Blocked refers to. The meter, badge, and remote chip are static; readable text carries the meaning without color. The 658 px All projects footer still clips the edge of `Builds: 8`, as in the picked picture. A separate footer fit fix can address that. The shared light red pill measured about 4.46:1 against its fill on these captures; a lighter wash would bring it above 4.5:1. The build kept the picked shared style.

## Differs from the pictures

- The current Local decision tab says **Needs you** after integration PR #451. Its PR cards retain the newer detail layout and already show Mergeable in both captures. This build does not restore the older PR card layout.
- An approved epic keeps its existing approval sign beside the epic ID, before the new meter, so the tooltip stays clear of priority. Neither pictured Atlas epic is approved, so this placement does not change those examples. The List tests check the approved variant at 548, 658, and 1198 px.

## Final gate

Passing HEAD: `78aff463b823bb1d79586215f26a32a05940e27f`. Cached integration base: `c22fcdb2ff331906118d90556d1d5f88254671a4`. Product commits: `fae9b0d5`, `8f65a68b`, and `61859218`.

From `~/dev/utils/docket`, ran the following in Herdr terminal `t4k7`. The coordinator approved the longer timeout because the machine had a gate queue after reboot.

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.37 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.37: ok
gates feat/docket-xg4.37-status-words: ok
```

Exit 0. [Gate receipt](gates.json). Earlier attempts recorded a Clippy failure, a slot-wait timeout, and the List regression in `gate-fail-1.log` through `gate-fail-3.log`. The queued `t4j6` attempt was cancelled before tests started, as directed. Focused test terminals: `t4bd`, `t4by`, `t4c4`, `t4c9`, `t4cd`, `t4ch`, `t4cp`, `t4d3`, `t4d4`, `t4dk`, `t4j0`, `t4j2`, `t4j4`, `t4j5`. No live children or remaining implementation work.

## Try it

Open the [capture manifest](evidence/manifest.json). Compare **epic-row** and **epic-reader** to see which epic gets Blocked. Compare **machines-summary** and **far-summary** to see the same `2 stuck` count. In **pr-mergeable**, look for Mergeable on the green PR badges next to the unchanged Ready ticket lane in the wide view.

For a local replay, run this from `~/dev/utils/docket-xg4.37`. It opens only a private Sway display, seeds fictional tickets in a temporary folder, renders both sizes, and prints the two new PNG paths before exiting. Omit `epic-row` to replay all five cases.

```sh
python3 target/status-followup-capture.py target/docket-xg437-native-fixture after "$(mktemp -d)" epic-row
```

This is a native window check. There is no devserve unit, URL, database, browser walkthrough, or video. The worktree's `target/` holds the scratch capture tools and replay binary.
