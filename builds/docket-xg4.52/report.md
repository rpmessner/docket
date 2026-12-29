# docket-xg4.52 design round: DRAFT report

## Finding: sweep of the all-projects footer, 600-1198 px
Measured in the offscreen window tests with made-up data (Global coordinator Live, 2 stalled, 7 running, limit 10, repo share "docket: 2 of 3"): the right edge of the "Limit for all projects: 10" button against the footer panel, every 20 px from 600 to 1198, and every 1 px from 840 to 930.

- Clips at **860 to 914 px**, inclusive. Of the 20 px steps those are 860, 880 and 900. Overflow past the panel is 55 px at 860 and 1 px at 914 (7 px past the window edge at 900, 48 px at 860).
- Fine at 600-859 px (below 860 the footer already uses the compact "Limit: 10" label) and from 915 px up to 1198 px.
- Cause: at 860 px the window stops counting as narrow, so the all-projects footer jumps back to the full wording ("7 running in all projects", "Limit for all projects: 10", a 226 px minimum width). That row needs about 915 px and nothing steps it down in between. The repo-scope footer measures its row and steps down; the all-projects footer never does.

## Option: short-limit (the only option)
From 860 px until the full row fits, the all-projects footer uses the compact capacity wording the narrow window already uses: "7 running", a "Limit: 10" button, then the repo share. The full wording tooltip stays ("Limit for all projects: 10" on hover and for screen readers). At 915 px and wider nothing changes, 1198 included, so the 1198 pictures show the unchanged footer.

Recommendation: short-limit. Prototype caveat: it steps down at a fixed width (930 px of content), because the row-measuring probe used by the repo footer cannot lay out the selectable status text in this footer. The real build should measure the row (or expose the full row's width) rather than hardcode a width, so a longer coordinator or repo name still steps down in time.

Tradeoff to look at in the pictures: at 860-914 px "Limit: 10" no longer says "for all projects". The "7 running" and "docket: 2 of 3" pair and the tooltip carry that, as in the narrow layout today.

## Spacing and the repo share
- Spacing: the first capture used the 3 px gap of the narrow footer, so Limit touched "7 running" and the divider touched "docket: 2 of 3". short-limit now uses an 8 px gap in this range (windows 860 px and wider only; below 860 px nothing changes). Re-swept 600-1198: still no clipping, and the row fits at 860 px (see width-860-dark).
- "docket: 2 of 3" is not new. It is the selected repo's share of the global limit, shown whenever the repo has a repo limit, in the all-projects footer too. Today's footer shows it at 1198 px (width-1198-dark/before.png), and today's narrow wording (below 860 px) shows it as well, so this option adds no new element. Only the 8 px gap in this range is new.

## Pictures (`.pi/design/docket-xg4.52/<state>/`)
Each folder has `before.png` (today) and `short-limit.png`. Crops are the footer strip at 2x.
- width-860-dark: before (worst clip), short-limit
- width-900-dark: before (the width the sweep found), short-limit
- width-914-light: before (last clipping width), short-limit
- width-1198-dark: before, short-limit (identical: unchanged)

No 658 px pictures: the footer there is already compact and unchanged by this option.

## Not done
Throwaway prototype on `design/docket-xg4.52-limit-clip`; no tests kept, no gate. Images are pinned at 0533d5b7.

## Images
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-860-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-860-dark/short-limit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-900-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-900-dark/short-limit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-914-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-914-light/short-limit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0533d5b7d707b5ca9b12532de99516e919bdc576/docket-xg4.52/width-1198-dark/short-limit.png?raw=true
