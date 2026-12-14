## Summary

The Timeline's rows read cleanly: the title gets its own full-width line, every row has a track under the date scale with its markers on it, and the Today rail runs unbroken through the list.

```diff
 Timeline row
-  title (cut at about 240 px) | markers floating at their date, no line when idle is unknown
-  id · status
-  "Idle / Age  — / 0d"          | Today rail drawn per row, broken at each gap
+  title, full width
+  track from the oldest date to Today, markers on it, aligned with the scale above
+  id · status
+  "idle 12 days, 40 days old" / "1 day old" / "created today"
+  Today rail continuous through adjacent rows; hover actions sit below the track
```

A marker's position still means its date: the scale above the rows is now the full row width, so "1d ago" on a two-day zoom is halfway across. Rows are taller, so fewer fit on screen.

Left alone on purpose: Still wanted, Backlog and Close as stale still appear on every row on hover, as the spec says. Whether fresh tickets should offer them is open for the owner.

## Try it

After the coordinator installs this and restarts the window: open **Timeline**. Titles are no longer cut while there is room; each row's circle sits on a line under its date; the vertical Today line is unbroken. Hover a row: the three actions sit below the line, clear of the rail. Scroll the wheel over the dates to zoom.

## Evidence

- **Before:** a 631 px row gave the title 243 px, and a 1-day-old ticket had no track at the midpoint of a two-day range.
  **After:** rendered tests check title width, every creation marker on its track, rail continuity, scale end points and zoom; the 13 Timeline and triage tests pass (row opening, keyboard triage, undo, scroll restoration).
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch, including the Graph change (re-run by the coordinator). No protected file changed.

Made-up data (tickets aged 0, 1, 10 and 40 days), offscreen captures:

| Before | After |
| --- | --- |
| ![before 830](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/before-830-timeline.png?raw=true) 830 wide: cut title, floating markers, broken rail | ![after 830](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/after-830-timeline.png?raw=true) Tracks, full titles, one rail |
| ![before 658](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/before-658-timeline.png?raw=true) 658 wide | ![after 658](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/after-658-timeline.png?raw=true) Same at narrow width |
| ![before 1198](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/before-1198-timeline.png?raw=true) 1198 wide | ![after 1198](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/after-1198-timeline.png?raw=true) Same at wide width |
| ![before two days](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/before-830-two-days.png?raw=true) Zoomed to two days | ![after two days](https://github.com/rpmessner/docket/blob/9dda952c53755aecf06c30922f604bc9ed896597/docket-dnc.37.28/after-830-two-days.png?raw=true) Yesterday's circle under "1d ago" |

**Not verified:** the installed window on the owner's desktop.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One view's layout. Rows are taller. No data, persistence or actions change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
