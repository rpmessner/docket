## Summary

The board is the only flow. Home and Triage are merged into one kanban Board: Backlog, Ready, In progress, Review, Blocked and Done. You schedule work by moving a card from Backlog to Ready, and everything downstream (slots, builds, questions, steps, pull approvals) reads the saved card. Go, Triage, the separate Backlog page, holds, pause and project parking are deleted. Each project migrates once on first load, and the record of that migration is committed with its tickets.

Visible changes: Home and Triage become the Board. The top bar's Needs you sits beside `Epic: all`. Graph loses batch Approve, approval preview and Undo, and Close epic. Its map shows grouping epics without a stage badge.

```text
before                                   after
Home  (Building / Finishing up /         Board  Backlog | Ready | In progress |
       On deck / Blocked lanes)                 Review | Blocked | Done
Triage, Backlog page, Go approvals       (deleted: move the card instead)
docket go / ungo / pause / resume /      (deleted)
  first / hold / release / park /
  unpark / triage / column switch
docket hold ID --reason ...              docket column wait ID --reason ... [--waits-on ID]
                                         docket column clear ID
new --owner-request  -> grants work      new --owner-request -> Backlog, provenance only
ready --go           -> launch list      ready --json + capacity + slot redeem
contract version 4                       contract version 5
```

```text
first load of a project (once)
  read tickets, old Go and Hold records
  save every card's column; a binding Stop hold becomes a Blocked wait with its instruction
  write tickets/.board-cutover.json (the migration record; commit it)
later loads
  read the saved board; old records are never consulted again
```

Fixes made along the way, each with a test that failed first: the List footer crashed on a second lease and lost the session chooser. Graph's map and Next/Previous now treat an epic as Finished when all its saved cards are Done. A no-change `docket update` leaves the file byte for byte. Switching projects restores the side you were on, so `/` works in Answered search again. The narrow Board no longer clips **In progress**.

Tickets: docket-uba.7 docket-uba.13 docket-uba.14 docket-uba.15 docket-uba.16
Design: Specified: the owner described the look
Visual change: docket-uba.7/board-home: Home becomes the six-column Board, project and All projects
Visual change: docket-uba.7/former-triage: the Triage tab is gone; the Board header sits in its place
Visual change: docket-uba.7/needs-you: one Needs you control right of `Epic: all`, reading `Needs you` or `N needs you`
Visual change: docket-uba.7/graph-controls: Graph's batch Approve, approval preview and Undo, and Close epic are removed; grouping epics on the map show no stage badge
Visual change: docket-uba.7/board-narrow: at 658px the Board keeps every column heading whole with Done expanded

## Try it

Nothing to try in your window until it is installed. Installing waits for dot-p3r (dotfiles guard, contract 5) and sk-04s.22 (skills wording) to merge. Once installed, open docket: each project opens on Board. Drag a card from Backlog to Ready and it becomes eligible for a build slot. Move it back and it isn't.

## Evidence

- **Before:** on main, the Board didn't exist. A Go approval or Triage action scheduled work, and Graph offered batch Approve and Close epic.
  **After:** checks on the final head `874f19f9`:

| Check | Result |
| --- | --- |
| `scripts/gate.sh` (fmt, clippy all targets, workspace tests) | passed at `874f19f9` (exit 0, 679s; 2371 Rust tests, 116 script tests, mac tests) |
| Window suite | 974 / 974 at `c70936fe`, Graph and picker 130 passed at `256db9ac` |
| Command-line suite | 643 / 643, including 130 slot and 42 Connect tests |
| Core | 653 / 653 |
| Connect, standalone | 42 / 42 |
| Slot check, collision check | pass; 15 / 15 |

Every deleted test is named in `builds/docket-uba.7/report.md` and the split reports, with the retired control it covered. No active test was waived.

Rows repeat per size and state, in the order the file names show (972x595 then 1642x685). The pictures use fictional Harbor and Garden projects in a private headless session, with the same normal build profile for both sides. Before is main. The Graph after-pictures are from `256db9ac`. The other after-pictures are from `c70936fe`, whose only difference from the head is the Graph map tile code. `874f19f9` changes only install script tests after `256db9ac`. `Needs you ?` on Graph is correct for this data: the fictional projects have no forge remote, so the pull count is unknown. With a valid pull listing the same chip shows `1`.

Captured: 3f7a93e0849ca31fcc2667d6a4d47a074de8f6ec 874f19f9363a85c84ee4360257d947b880549e2f

| Change | Before | After |
| --- | --- | --- |
| docket-uba.7/board-home | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/before-972x595-project-home.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/after-972x595-project-home.png?raw=true) |
| docket-uba.7/board-home | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/before-1642x685-project-home.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/after-1642x685-project-home.png?raw=true) |
| docket-uba.7/board-home | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/before-972x595-all-projects-home.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/after-972x595-all-projects-home.png?raw=true) |
| docket-uba.7/board-home | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/before-1642x685-all-projects-home.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-home/after-1642x685-all-projects-home.png?raw=true) |
| docket-uba.7/former-triage | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/former-triage/before-972x595-former-triage.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/former-triage/after-972x595-former-triage.png?raw=true) |
| docket-uba.7/former-triage | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/former-triage/before-1642x685-former-triage.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/former-triage/after-1642x685-former-triage.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-972x595-project-zero-asks.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-972x595-project-zero-asks.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-1642x685-project-zero-asks.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-1642x685-project-zero-asks.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-972x595-project-one-ask.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-972x595-project-one-ask.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-1642x685-project-one-ask.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-1642x685-project-one-ask.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-972x595-all-projects-zero-asks.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-972x595-all-projects-zero-asks.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-1642x685-all-projects-zero-asks.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-1642x685-all-projects-zero-asks.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-972x595-all-projects-one-ask.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-972x595-all-projects-one-ask.png?raw=true) |
| docket-uba.7/needs-you | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/before-1642x685-all-projects-one-ask.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/needs-you/after-1642x685-all-projects-one-ask.png?raw=true) |
| docket-uba.7/graph-controls | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/before-972x595-graph-focus.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/after-972x595-graph-focus.png?raw=true) |
| docket-uba.7/graph-controls | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/before-1642x685-graph-focus.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/after-1642x685-graph-focus.png?raw=true) |
| docket-uba.7/graph-controls | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/before-972x595-graph-map.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/after-972x595-graph-map.png?raw=true) |
| docket-uba.7/graph-controls | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/before-1642x685-graph-map.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/graph-controls/after-1642x685-graph-map.png?raw=true) |
| docket-uba.7/board-narrow | ![before](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-narrow/before-658x689-board-done-expanded.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1750e5eca78b2cb462d1624eab7b8f8c3953493b/docket-uba.7/board-narrow/after-658x689-board-done-expanded.png?raw=true) |

## Merge Danger

**Door:** one-way

The first load of v5 writes each project's migration record and saves its board. Rolling back means restoring the prior Git records before running an older docket. A mixed-version launch is not supported.

**Blast Radius:** wide

Every project, the owner's window, and the consumers that call removed commands: dotfiles' guard (dot-p3r), skills' wording (sk-04s.22) and form-engine's coordinator. Foreman only uses `docket connect` and is unaffected. Install order: this PR, then dot-p3r, then the guard declaration, then sk-04s.22, then install.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
