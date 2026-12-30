# Remote Triage build

Remote Triage shows the peer’s First, In turn and Paused lists. Selecting a card shows what it waits for and what it holds up. There are no Triage edit controls. Timeline stays. Older peers show an update notice only in Triage; a failed Triage read keeps the last complete page and shows its age next to the warning.

**Try it:** In `docket ui`, open another machine’s tab, then **Triage** (under **Tickets** in a narrow window). Compare the three columns with Triage on that machine. Select a paused card to see what it holds up. Disconnect the machine after a successful read: the cards stay and **Last read** ages. On an older peer, check the update notice in **Triage**, then click **List** to confirm that its tickets still load.

**Checked:** Private Sway, 1600 × 1000, light theme. Both sides used normal `dev` builds, the same Harbor checkout and isolated Herdr and forge fixtures. The peer endpoint ran the real Docket CLI. Compared the peer’s Local Triage with the remote reader; checked that mouse, keyboard and drag attempts did not change the saved First order or pause. Checked an older binary’s Board, List, Graph, Backlog, Timeline and decision tabs. A partial read kept the last complete page, a never-read failure showed the Retry state, and a successful refresh replaced the First order. No live SSH or GitHub account was used.

**Gate:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed on the captured head (630s). All 20 focused Triage window tests passed after merging #674. `docket check` found no errors and reported existing ticket warnings. The private capture session is closed.

**Integration:** Merged #674 before capturing. Local and remote share `crates/docket-core/src/triage.rs`; Local’s new epic disclosure reads its children from that model. The under-tabs strip is `reader_status` in `crates/docket-window/src/machines/view.rs` for `docket-boo.8` to reuse.

[Four before/after pairs](evidence/manifest.json) · [Selected paused card](evidence/extra/build-after-selected.png) · [Peer’s Local Triage](evidence/extra/build-peer-local-triage.png) · [Partial read](evidence/extra/build-after-partial.png) · [Never read](evidence/extra/build-edge-never-read.png) · [New First order](evidence/extra/build-edge-refreshed-order.png)

Captured: 897845bc03c92c1e1641c92449d2e0a975935fc4 226fcc4fda734378cf6906c4887d3d8654959202
