## Summary

Tickets: docket-2ht.7
Design: docket-2ht.7 docket-q-fc6ca4e70cbc6a2e bd26a0bd6799fb179fe1ca2766bf5efe57b2f591d051b42543d4693ea1c7f03b Strip sub-row
Visual change: docket-2ht.7/not-enabled-658-light: a muted line says automatic updates aren't enabled on the far machine.
Visual change: docket-2ht.7/ready-658-light: a green Ready to relaunch line with both short revisions.
Visual change: docket-2ht.7/retrying-cli-1198-light: a red Retrying line naming the failed stage, showing the far CLI's revision while its window is closed.
Visual change: docket-2ht.7/updating-details-1198-dark: a yellow Updating line, with Details open showing both full revisions and a note.
Visual change: docket-2ht.7/version-unknown-658-dark: an orange Version unknown line.
Visual change: docket-2ht.7/waiting-hook-1198-dark: an orange Waiting for hook update line.
Visual change: docket-2ht.7/waiting-reconnect-658-dark: an orange Waiting for reconnect line with the last known revision and its age.

The owner's pick, Strip sub-row. During an update the far tab now says which revision each side runs, and why they differ.

```text
far snapshot  Overview.revision (optional; older peers omit it)
  running window SHA (only while a window is open), installed CLI SHA, updater phase, failure stage
updater_schedule.py  writes blocker: fork | hook while waiting
Agreement machine (docket-core, docket_fsm)
  Unchecked, Agreed, Different, LastKnownDifferent, Unknown
  only a fresh match clears a difference; losing the peer keeps the last known revision
machine strip
  + revision line   [mark] Here c7e4a92 · cedar_mac 8f3c2a1  [pill]   Details ▾
                    hidden while the revisions agree
```

## Evidence

| Change | Before | After |
| --- | --- | --- |
| docket-2ht.7/not-enabled-658-light | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/not-enabled-658-light/before-not-enabled-658-light.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/not-enabled-658-light/after-not-enabled-658-light.png?raw=true) |
| docket-2ht.7/ready-658-light | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/ready-658-light/before-ready-658-light.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/ready-658-light/after-ready-658-light.png?raw=true) |
| docket-2ht.7/retrying-cli-1198-light | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/retrying-cli-1198-light/before-retrying-cli-1198-light.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/retrying-cli-1198-light/after-retrying-cli-1198-light.png?raw=true) |
| docket-2ht.7/updating-details-1198-dark | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/updating-details-1198-dark/before-updating-details-1198-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/updating-details-1198-dark/after-updating-details-1198-dark.png?raw=true) |
| docket-2ht.7/version-unknown-658-dark | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/version-unknown-658-dark/before-version-unknown-658-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/version-unknown-658-dark/after-version-unknown-658-dark.png?raw=true) |
| docket-2ht.7/waiting-hook-1198-dark | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/waiting-hook-1198-dark/before-waiting-hook-1198-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/waiting-hook-1198-dark/after-waiting-hook-1198-dark.png?raw=true) |
| docket-2ht.7/waiting-reconnect-658-dark | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/waiting-reconnect-658-dark/before-waiting-reconnect-658-dark.png?raw=true) | ![](https://github.com/rpmessner/docket/blob/82a1f5d36c446631053fe32cd89c94d4c1cc227d/docket-2ht.7/waiting-reconnect-658-dark/after-waiting-reconnect-658-dark.png?raw=true) |


Captured: cd47da014d6aa7a38597e48350d48cbed828b033 c2c6a24ed7cb7399ea4de17149927ca1ce572241

Made-up machines (cedar_mac, maple_mac), dark and light, 658 and 1198.

- Window tests (`input_tests/machines/revision.rs`): hidden when agreed; the pinned phrase and short revisions; Details expands the full revisions; closed window labelled as CLI; last known on reconnect; version unknown; not enabled; relaunch pending.
- `remote_chip_click_switches_in_one_frame_with_revision_line`: with the line showing, a far project chip click switches in one draw at 1198 and 658. A first version of this build masked that test by hiding the line; the real cause was the line reusing the machine name as its hit label, now prefixed.
- Core tests: every transition declared once; only fresh agreement clears; updater status mapping; a missing status file.
- Full gate recorded with closeout at the head.

Dev builds without `DOCKET_SOURCE_SHA` have no revision for this window, so every far machine reads Version unknown there; installs always set it.

## Not pictured, follows the pick

Cases the pictures didn't cover, each shown with a pill from the picked set (made-up data):

| Case | Capture |
| --- | --- |
| Far window older than its installed CLI: Ready to relaunch | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/ready-older-window-1198-dark.png?raw=true) |
| Far window closed, updater current: CLI revision, no pill | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/closed-current-1198-light.png?raw=true) |
| Updater offline: Waiting for reconnect | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/offline-updater-658-dark.png?raw=true) |
| Rejected, replayed or incompatible: Version unknown | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/unverified-658-light.png?raw=true) |
| Retrying with no recorded stage: Retrying | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/retrying-no-stage-658-dark.png?raw=true) |
| Revisions agree: no line, as today | ![](https://github.com/rpmessner/docket/blob/febd7ac971bee63f7e9ac8868d23faeddd0fe35e/docket-2ht.7/not-pictured/agree-1198-dark.png?raw=true) |

New wording beyond the design table: "Update c7e4a92 is installed on cedar_mac. Click 'Relaunch to update' there to switch." and "… could not verify its update".

## Merge Danger

**Door:** two-way

**Blast Radius:** far tab

A new optional field in the far snapshot (older peers omit it and show nothing new) and one more field in the updater's status file.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

