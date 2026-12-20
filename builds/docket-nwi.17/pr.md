## Summary

Tickets: docket-nwi.17
Design: docket-nwi.17 docket-q-c343bfc2895ad81b 93f17026a39c201b87b587767a42e1eda21826f5ebdc595f0642b55f55c7c980 Detail under ticket
Visual change: docket-nwi.17/waiting-new: a new build waiting for a slot shows its place and what's ahead under the title.
Visual change: docket-nwi.17/waiting-design: a design round waiting shows its place the same way.
Visual change: docket-nwi.17/waiting-fix: a fix round waiting shows "Fix round · next in line".
Visual change: docket-nwi.17/granted: a granted ticket reads "Slot granted" with its start-by time.
Visual change: docket-nwi.17/lapsed: a lapsed grant says so under the title.
Visual change: docket-nwi.17/running-ungranted: a build running without a grant is flagged under the title.

Work approvals reads the same ranked queue as `docket capacity` and shows each ticket's slot state under its title, visible even when the row is collapsed. The window sends a grant notice for a new grant and no longer sends a "ready" notice for a ticket still waiting behind another project's grant.

```diff
 Work approvals row
   status column            Waiting for a slot / Slot granted / ...   (sentence case, as the ledger)
+  detail under the title   3rd in line · behind docket-x (fix round) and sk-1 (skills' guaranteed slot)
 window wake
-  any refresh with a ready ticket -> "[docket] ready: X"   (repeated while it waits)
+  ready only when nothing ranks ahead of it; a new grant -> one grant notice
```

## Evidence

Made-up data, dark, 750 wide.

Captured: 3dc6286fabc6f51c23a8a45165990188bb841be5 5606764601175d3457d7e4e0b343fd8e048ec0ef

| Change | Before | After |
| --- | --- | --- |
| docket-nwi.17/waiting-new | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-new/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-new/after.png?raw=true) |
| docket-nwi.17/waiting-design | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-design/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-design/after.png?raw=true) |
| docket-nwi.17/waiting-fix | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-fix/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/waiting-fix/after.png?raw=true) |
| docket-nwi.17/granted | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/granted/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/granted/after.png?raw=true) |
| docket-nwi.17/lapsed | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/lapsed/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/lapsed/after.png?raw=true) |
| docket-nwi.17/running-ungranted | ![before](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/running-ungranted/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4193fa4b8a84326fa5cc5f3763936155c2586f09/docket-nwi.17/running-ungranted/after.png?raw=true) |

- **Before:** `another_projects_grant_blocks_the_ready_wake` failed: the window sent `[docket] ready: test-1.1` while another project held the grant.
  **After:** the same waiting ticket, fed the same facts three times, sends zero ready notices; a new grant sends exactly one grant notice. All three slot wake tests pass.
- Native window on headless Sway with scratch projects: the window and `docket capacity` agree on the waiting order. A real history permission error recovers on the next poll.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 0fba8c76 on base 7eb28887; 56067646 merges 3dc6286f (with nwi.18's allocation; conflicts in the slot reader, refresh wiring and slot projection resolved), with the 6 focused approvals and footer tests passing; the Builds footer shows the same grant as the approval row.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Display and notices only; the slot ranking and lifecycle are the existing ones. CLI labels and stored values are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
