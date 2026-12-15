# docket-q90 · Work approvals design round

I recommend **Layout B**. The two shaded rows make the scope easy to find. In the 1198 split, Compact saves 88 px on the full proposal but only 16 px on the long risk because its narrower paragraphs wrap more often. Both show the entire risk before the actions.

Static offscreen mockups, not product captures. I used the bundled Geist font, default theme, current button and pill sizes, and the tab strip from docket-jei’s offscreen work fixtures. The PNGs are full-height slices of one invented queue at 2×, not claims that every action fits above the fold. At 658 the desk switches to the Decisions tab (658 px); at 1198 the 65% ticket share and divider leave 418 px. The cards have 12 px New or 16 px legacy gutters on each side.

Folder: `/home/rpmessner/dev/utils/docket-scopecard-round/.pi/design/docket-q90/`. Each change below has **Layout B** (`layout-b.png`, labels above answers, two shaded scope rows) then **Compact** (`compact.png`, aligned labels and coloured scope rails). Coordinator’s pr-assets commit: `e3a85366235033b37d683a1c03c990e38dc80ad8`.

## full-658 · Full proposal and design notice
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/full-658/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/full-658/compact.png?raw=true

## full-1198 · Full proposal and design notice
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/full-1198/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/full-1198/compact.png?raw=true

## risk-658 · Four paragraphs before Approve and Move to Backlog
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/risk-658/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/risk-658/compact.png?raw=true

## risk-1198 · Four paragraphs before Approve and Move to Backlog
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/risk-1198/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/risk-1198/compact.png?raw=true

## mix-658 · Approve all ready, two missing answers and a ready chore
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/mix-658/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/mix-658/compact.png?raw=true

## mix-1198 · Approve all ready, two missing answers and a ready chore
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/mix-1198/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/mix-1198/compact.png?raw=true

## new-658 · Short New chore with Keep in Backlog
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/new-658/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/new-658/compact.png?raw=true

## new-1198 · Short New chore with Keep in Backlog
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/new-1198/layout-b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e3a85366235033b37d683a1c03c990e38dc80ad8/docket-q90/new-1198/compact.png?raw=true

## Review and checks

- Standards: no tracked diff or prototype commit against `86aaae866c422d02378fff23794095cfbbb54d97`. Reviewed ignored mockups directly. No protected files changed. No open findings.
- Spec: extended the long risk fixture so even Compact runs past a short split viewport. Visually checked wrapping, hierarchy, spacing, type, coloured labels and action positions. The gap row names Leaves alone and Risk or cost and offers only Move to Backlog. Bulk counts the ready chore, full proposal and risk, not New or the gap. No clipping or hidden answers found. Compact trades reading width for density. No open design blockers.
- Risk: no persistence, wire, API, shared config or concurrency changes. Static pictures do not verify input, freshness checks, Go eligibility or actual scrolling. Empty, loading, receipts and error handling are unchanged and not pictured.
- Design gate: 16 distinct PNGs, two per change, all 16 byte-identical to the pinned Git blobs. `git diff --check` clean. Main `docket check`: valid, zero errors, nine unrelated claimed/nothing-running warnings. No product build, tests or Rust gate per design-only brief. No scratch terminals or desktop windows.

Remaining: coordinator files the pictured choice. Owner selection, implementation and rendered input tests are still pending. Ticket remains open for that work.
