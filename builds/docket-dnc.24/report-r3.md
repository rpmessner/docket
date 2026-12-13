# docket-dnc.24 · Timeline

`feat/docket-dnc.24-timeline` on `670a0338e8bf130593131104e226415c9a6329a3`. Clean worktree. Hooks passed. No push or PR.

- `a62549d4633e0c0cb6455e292cc4e62ff537a276` — expose core calendar offsets for note/status marks without a window date dependency.
- `a2bc35de614e6c76bfbfd533bc0dcdc3e3e5e11c` — background `Repository::ages` per repo snapshot, layout, GPUI rows, navigation, drawer and document states, wire command, summary and help.
- `80f10173192e163edc93e3d2f4d9d0080ed2ee72` — axis zoom and pan, scroll/viewport capture and narrow row polish.

## Try it

From `docket-timeline` run `target/debug/docket ui`. Click **Timeline** after Questions. Select docket: expect the epic and two older commits first, with amber idle bars, then same-day rows. Click a row, open a document, go back, close. On a narrow window the drawer takes over the body. On a repo spanning several weeks, wheel up over the date labels to zoom, drag right there to see earlier dates. Wheel over rows scrolls the list. Click Timeline again to reset.

For CLI control first check `target/debug/docket ui state` and choose your PID via `DOCKET_WINDOW_PID`. On docket use `target/debug/docket ui send timeline`, `target/debug/docket ui send select docket-dnc.24`, then `target/debug/docket ui send close`. Expect Timeline → TimelineReading → Timeline. `ui events --summary` includes “show Timeline”.

## Visual comparison

Compared [A](evidence/A-small.png) and its HTML to [Timeline](evidence/timeline-r3.png) and [drawer](evidence/timeline-drawer-r3.png). Docket, 492 × 689, isolated runtime/state/config, copied theme, verified PID 2422754 on DP-2 workspace 11. I reported closure without verifying it. The coordinator closed PID 2422754. I then verified that neither scratch PID appeared in `ps` or `hyprctl clients -j`. For future scratch runs, require both checks before reporting closure; a conditional kill can silently skip a rebuilt binary. No private repo data.

- Kept A's status stripes, two-line tickets, created ring, note diamond and commit dot. Replaced prototype navigation with the real shell. Metadata uses recorded status/readiness rather than live sessions. Shortened the single-commit label to a superscript ¹ with legend after the first capture showed clipping. This is not proof of import.
- Per brief: longest idle first, unknown last, idle / age instead of Review, no thresholds. Added the amber idle segment, today rule and status-since square below the line. Coincident marks stack. Unknown Git history gets a dash and no commit or idle bar.
- Relative day ticks rather than fixed calendar labels. Oldest nonclosed creation to today, minimum one day. All visible docket tickets were created today; three commits predate creation by one day. These are actual Git offsets, not inferred activity. Titles truncate earlier than in the wide mock-up.

## Review against base

**Standards — ready.** Navigation uses the exhaustive table; axis input reuses graph's gesture machine and horizontal 4 px tolerance (`timeline.rs:109`). No protected changes, dependencies, lint exceptions, new writes or Herdr coupling. `model.rs:28` prepares every repo off the UI thread on each watched reload, not on frame render. Tradeoff: history work scales with all configured repos, even off Timeline.

**Spec — ready for this slice.** Verified CLI navigation, refusal of a non-row, log summary and GPUI click. Axis math tested on a 60-day fixture, not interactively zoomed on the one-day capture. `timeline.rs:137` hides marks outside the visible dates, including pre-creation history older than the entire axis; numerical idle still shows. The existing watch refreshes snapshots; no new midnight timer or Git-only ref watcher, so those changes alone can wait for another reload. `timeline/view.rs:93` handles zoom on the axis only; the log records wheel input as scroll, not Graph zoom. No dedicated Timeline zoom fields in `ui state`.

**Out of scope:** no triage writes. For a later decision, offer Still wanted as a dated note, Defer as an explicit dated reminder (not ticket status), and Close with mandatory reason and confirmation. Route approved writes through core after rereading the ticket, refuse stale selections, then refresh. No ticket schema changes in this slice.

## Verification

Red then green: empty layout, missing Timeline footer destination, unchanged 60-day zoom. Coverage includes null history, single commit, one day, ordering, pan bounds/threshold, machine table, document origin and GPUI navigation/row click/close. 36 window tests passed. `docket check` valid, `git diff --check` clean. `scripts/gate.sh` exited 0:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (134 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.226s

OK
```
