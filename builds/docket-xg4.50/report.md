# docket-xg4.50 design round: DRAFT report (partial: pill not reproduced)

## Finding: the empty pill did not reproduce
I swept the real footer in offscreen window tests (made-up Atlas data, ~150 captures, dark and light). Covered:
- Widths 240-1198 px (every 20 px from 600 to 1000).
- Repo scope and epic scope; coordinator Start (none running) and Focus (running); Starting and Focusing progress.
- Herdr offline, launcher missing, 0/1/2 stalled, and the all-projects footer with the global coordinator Live.
- With and without the Check-ins trigger (it shows the words "Check-ins: 0 enrolled" at 760 px and wider).

Every footer control keeps its full height (24-32 px) and has a label. Nothing is 8 px tall. The footer's controls are fixed-height flex items, so a vertical collapse of this kind needs a different cause than width squeeze.

Not covered (need setup the fixtures lack): coordinator stopped, resume failed or ended; choose-coordinator; parked and watched footers. The update pill is in the top machine bar, not the footer, so I did not treat it as the footer pill. I could not reproduce any Mac-only state (updater enrolled or failed, desktop pinned) from this Linux fixture.

## Nearest real defect: a control loses its words
The epic button (`Focus/Start <epic title> coordinator`) shrinks its title to an ellipsis between about 600 and 660 px: "Focus … coordinator" at 600, "Focus Atl… coordinator" at 620. It is the only footer control that loses its words. See `before.png` in each folder.

## Option: epic-word (the only option)
Below the narrow-window breakpoint the epic title is replaced by the word "epic": "Focus epic coordinator" / "Start epic coordinator". The full title stays in the tooltip. At 600 px the row cannot fit it, so the existing wrapped layout shows the full title. At 1198 px nothing changes (the title fits), so no wide pictures.
Recommendation: epic-word, plus a defensive fix for the real ticket: give every footer chip and button a minimum height, so none can draw as a flat outline.

## Separate finding
All-projects footer at 900 px clips the "Limit for all projects: 10" button at the right edge (the Limit border is cut). Worth its own ticket.

## Pictures (`.pi/design/docket-xg4.50/<state>/`)
- focus-658-light: before, epic-word
- start-658-light: before, epic-word
- focus-620-dark: before, epic-word
- focus-600-dark: before, epic-word (wrapped layout)

## Remaining
The pill itself is unreproduced. Ask the owner for the window width, project (repo or All projects) and coordinator text from the Mac screenshot, or a capture of the footer from work_mac's docket session at the exact head.

Branch commit: throwaway prototype only; no gate (design round).

## Images
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-658-light/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/start-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/start-658-light/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-620-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-620-dark/epic-word.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-600-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cfaaf36e1f26e7850d95aca74c9b0cab56ff41ad/docket-xg4.50/focus-600-dark/epic-word.png?raw=true
