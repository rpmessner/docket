# docket-3v5 · List rows, round three

I recommend **Sign before the number**. Approval stays visible beside the ticket you’re reading, without shortening its title. All three choices keep the 44 px rows and align the state words across P0–P4. The pictures show proposals only, one whole window each. No comparison panels, overlays, captions or tooltips.

## UI evidence

Folder: `~/dev/utils/docket-listrows-round3/.pi/design/docket-3v5/`. Each option has changes `narrow3` (658 × 885) and `wide3` (1198 × 886). I inspected all six at full size and compared each file byte for byte with the coordinator’s `pr-assets` commit. All six hashes are distinct from one another and the earlier pictures.

### A · Sign beside the state (`sign`)

A green circle-check has its own 15 px slot before the state. Easy to scan down the column; costs 27 px of title width including the gap.

Change: narrow3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/narrow3/sign.png?raw=true

Change: wide3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/wide3/sign.png?raw=true

### B · Sign before the number (`line`)

The 14 px circle-check starts the second line. An empty slot keeps numbers aligned on unapproved rows. Only the second line gives up 18 px.

Change: narrow3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/narrow3/line.png?raw=true

Change: wide3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/wide3/line.png?raw=true

### C · Filter only (`none`)

The Approved filter sits beside Done, shown off. No sign or approval note in mixed results. The reader remains the place to check approval source.

Change: narrow3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/narrow3/none.png?raw=true

Change: wide3
Image: https://github.com/rpmessner/docket/blob/453abe258fe86624d9fd18e41d321baeeaf7bdf3/docket-3v5/wide3/none.png?raw=true

## Measured bounds

Real GPUI List in `Session::save_offscreen_fixture`, whole window reduced from 2×. The 20 fictional tickets include a 160-character title and 90-character epic together on `docket-dnc.37.17`, Building, P0, Changed 12d ago. The rest include P1–P4 and all four states. I rendered top and scrolled end at each width for each option. All 18 native renders matched a second run byte for byte. The extra width, 548, is the ticket-pane minimum in `divider.rs`, not a claim about arbitrarily small standalone windows.

I paired headless row rectangles with painted pixels from the 2× captures. Across 180 row cases (1,080 text runs), relative vertical ink bounds in px, end exclusive: title 7–19, number/epic 27.5–38.5, state 17–28, priority 17–27, age 7.5–18.5, changed 27–38. Every row is [0,44). Minimum bottom clearance 5.5 px. No third line.

Maximum right edges across all 20 rows, in logical px from the window left. Next column is A’s check slot or B/C’s state. Gap uses the farther of the two text edges, including unshortened text.

| Width | Option | Title end | Number/epic end | Next column | Gap |
|---:|---|---:|---:|---:|---:|
|548|sign|238.5|236.5|255|16.5|
|548|line|264|264.5|282|17.5|
|548|none|264|263.5|282|18|
|658|sign|343|344|365|21|
|658|line|365.5|370|392|22|
|658|none|365.5|370|392|22|
|1198|sign|872|634.5|905|33|
|1198|line|897|652.5|932|35|
|1198|none|897|634.5|932|35|

Titles start at x=50, metadata at 50.5 (68.5 in B). Both use GPUI single-line ellipsis. Compared with wide runs, including the stress title shortened even at 1198, all 77 shortened runs had the low dot ending in the final 6 px (56 at 548, 18 at 658, 3 at 1198). Minimum clearance exceeds 8 px.

| Width | State ink | Priority ink | Dates ink | Viewport y | Whole rows at top |
|---:|---|---|---|---|---:|
|548|283–326|367–382.5|396–490.5|294.5–823|12|
|658|393–436|477–492.5|506–600.5|264.5–837|13|
|1198|933–976|1017–1032.5|1046–1140.5|221.5–838|14|

Priority has an 18 px slot. At least 13.5 px separate its ink from the dates. Dates fit the existing 128 px column. Each viewport has 0.5 px left after the final complete row; no next-row text appears. Row 20 is visible after scrolling. Local evidence: `.pi/design/replay/` (bounds and captures), `.pi/design/measure.py`, `.pi/design/ink` (run bounds).

## Critique and scope

- Major, hierarchy and density: the existing approval note adds a third line. All three proposals remove that line. The legend in A/B explains the check without a floating note. C sacrifices at-a-glance approval. None of these pictures distinguishes direct from inherited approval; the reader keeps the original wording. This is a design choice, not verification of the original ticket’s approval-source interaction.
- Minor, composition and typography: content-sized priorities shifted state words. Fixed slots preserve vertical alignment (Law of Continuity). At 548 the original wrapping layout left Last change alone on another line with the extra filter. Grouped Sort by with all its choices in every prototype. No other text crossing found in the tested data, including dates and search controls.
- Colour and affordance: the outlined green check differs in shape from the solid Ready dot. The selected row retains the existing background. No new issues seen. Brand lens skipped: no brand reference files. Only the populated state changes; empty, loading, partial and error states are outside these mockups.

## Data
Skipped: no storage table or column changes.

## State
Skipped: no state table or event changes in the mockups.

## Flows
Skipped: data and state unchanged.

## Standards

Reviewed `3b661f4a68712a1a4203917d413e2d1c026f909b...f007a20708268b38f936b45b33cea2ca6bb8d1ac` locally. Fixed Clippy’s stdout finding by saving bounds beside each capture. No protected files or lint exceptions. No open important or critical findings.

## Spec

Six full-window renders, all required widths and stress checks above. Fixed the orphaned sort control and used heights that finish on complete rows. No outstanding mockup requirement. The Approved filter is a visual state only. Live filtering, hover, approval source disclosure and reader changes are not implemented or evaluated here.

## Risk

Throwaway prototype only. No persistence, wire format, public API, shared configuration or concurrency changes. The fixture overrides results only in test builds with `LIST_OPTION` set; use it only on the focused test. Sort grouping also changes prototype layout outside the fixture. Do not merge. No child terminals or desktop windows opened.

## Final gate and remaining work

`scripts/gate.sh` exited 0 on throwaway `f007a20708268b38f936b45b33cea2ca6bb8d1ac`. Formatting, Clippy and workspace tests passed (window: 439 passed, 0 failed, 0 ignored). Advisories, bans, licenses, sources, lint floor (68 entries in 6 crates), platform boundary and text guard (789 tests, 0 expectations) passed. Python: 10 passed. Log: `.pi/design/gate-final.log`. Main-checkout `docket check`: valid, no errors; unrelated claimed-but-idle warnings for docket-4bo.13 and docket-ho9.

Ready for the owner’s design choice. Implementation and live interaction checks remain for the subsequent build.
