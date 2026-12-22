## This round
The coordinator is now t5cg (t4d6 ended). The work_mac checks session ran your capture script at e161db2c and got no pictures. It ran once, with the Mac in dark, and stopped on the first menu with: "Another window overlaps the scratch capture; no PNG saved for docket." The accessibility line was "AX docket: Hide docket, Quit docket". Accessibility permission was fine (no prompt), no PNGs were written and no scratch window was left behind. Something over that display area, probably one of the owner's always-on-top windows or a notification, trips the new one-display-crop overlap check.

Do this now:

1. When the overlap check refuses, make the script print what overlaps: for each overlapping window its owner app name, window layer and bounds, and nothing else. No pixels, no window titles, no screen content: the repo is public and that Mac holds private work.
2. Decide from what you can reason about without a Mac whether the check is too strict (for example it counts menu bar extras, the Dock, or windows on another layer that can't cover the crop) and narrow it only where you can say why that is safe. If you can't tell without the log, change nothing but the logging.
3. Keep everything else as it is: one native shot per menu, the masked status area, each PNG saved on its own.
4. Run the focused Linux gates you ran before, commit, and send me the new head and what the Mac session should run and expect, as `[docket-e8q report] PATH` to t5cg. I pass the head to the Mac session; you never contact work_mac yourself.

The integration tip moved to 87e8c8a9 and main changed today; don't merge anything for this round.
