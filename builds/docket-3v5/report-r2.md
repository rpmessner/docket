# docket-3v5 · List approval mockups, round 2

I recommend **Sign before the number**. It preserves title space at 658 px, keeps approval visible while scanning titles, and leaves the number and epic in one muted style. The check takes 18 px from the second line only. Choose **Sign beside the state** for a separate approval column, or **Filter only** if you don't need to see approval while scanning mixed results.

## Why Ready shifts

Yes, today's misalignment is real. In `crates/docket-window/src/list/view.rs` at `508aa15`, the 72 px state cell precedes a content-sized priority and a fixed 128 px date cell. P1 is narrower than P2, so the flexible title absorbs the difference and pushes Ready right. Selection changes only the background. In the 658 px native capture, Ready begins at x=397 on the first P1 row and x=394 on the selected P2 row. The proposals reserve 18 px for priority. Ready begins at x=393 on both rows and the P3 example in all three proposals (first bright pixel measured at 2×). The separate overlap comes from centering three lines in the virtual list's 44 px row.

## UI evidence

Folder: `~/dev/utils/docket-listrows-round2/.pi/design/docket-3v5/`

Each picture shows today first. Real GPUI List panes from `Session::save_offscreen_fixture`, with a 50% split at 1316 and 2396. Cropped to the List, reduced from 2×, then captioned and stacked. No HTML or desktop capture. Same 12 fictional rows, all four states, direct and inherited approvals, long titles and epics. Row 4 is selected, row 9 shows hover. Hover, tooltips and the proposed filter are rendered fixture states, not new interaction logic. Empty, loading, partial and error states are unchanged and outside this populated-row comparison.

### A · Sign beside the state (`sign`)

Fixed 15 px check slot before the state, away from the solid Ready dot. Empty when unapproved. The slot and gap cost 27 px of title width. A and B keep “Approved” or “Approved via …” in the tooltip and reader.

Change: narrow (658 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/narrow/sign-658.png?raw=true

Change: wide (1198 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/wide/sign-1198.png?raw=true

### B · Sign before the number (`line`)

A 14 px circle-check starts the second line on approved rows. Empty slots keep every number aligned.

Change: narrow (658 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/narrow/line-658.png?raw=true

Change: wide (1198 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/wide/line-1198.png?raw=true

### C · Filter only (`none`)

No row note or sign. Approved sits beside Done, shown off to preserve the mixed list. The reader retains the source.

Change: narrow (658 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/narrow/none-658.png?raw=true

Change: wide (1198 px)
Image: https://github.com/rpmessner/docket/blob/07999148ee4a5183e4886a2fc97f01575c7f608f/docket-3v5/wide/none-1198.png?raw=true

## Capture critique

- Major, hierarchy and density: removed the third line and competing bold label. No chip. Titles remain primary, with single-line ellipses when needed.
- Major, colour: the reader and Work approvals actually draw `Icon::Approved` with `t.closed`, gray in the default theme (`go/view.rs`, `go/approved.rs`). A and B use that same outlined check in theme green with a legend, distinct from Ready's solid dot. Per coordinator, the reader sign would also turn green for either sign choice. No reader change in this prototype.
- Minor, composition and typography: fixed the drifting state column and reserved B's check space even on unapproved rows (Law of Continuity). All proposals retain the same baselines and 44 px height.
- Minor, affordance: moved and sized the example tooltip to clear the next row's text. Real tooltip placement will need to handle arbitrary content. Hover and selection share the existing surface colour; C has no tooltip to distinguish them. No new selection treatment proposed. Brand lens skipped: no brand reference files.

## Data, state and flows

Data skipped: no table or column changes. State skipped: no new state table or event in the mockups. Flows skipped because both are unchanged. No product build or Try it.

## Standards

Reviewed `508aa15d931425d90383f99c0d89056d6c23cc56...a984fcf` locally. Fixed initial lint issues and the text guard's ignored-test finding by running row-height assertions in the ordinary suite. No protected changes or outstanding standards findings.

## Spec

The four capture runs passed at both widths, checking 44 px heights at the first, selected and last rows. Six distinct PNGs (658×1436 and 1198×1436), none reused from round one. Current panels have identical pixel hashes within each width. All six files matched the pinned commit byte for byte via `git show` and `cmp`. No open critical or important mockup findings. This does not verify live tooltip or filter behaviour.

## Risk

Test-only options and fabricated data; no persistence, public API, wire, shared config or concurrency changes. Do not merge. The fixture reads LIST_OPTION only in test builds; set it only for the focused capture command. No child terminals or scratch windows.

## Final gate and remaining work

Throwaway commits `55af5c35243e73b89f366d3f7d8a015058b9bdd9` and `a984fcf62756097de6472858133fbd916e1d7edb`. Final `scripts/gate.sh` exit 0: window 437 passed, 0 failed, 0 ignored; advisories, bans, licenses and sources OK; lint floor OK (68 entries, 6 crates); platform boundary OK; text guard OK (787 tests, 0 expectations); Python 10 tests OK. Log: `.pi/design/gate-final.log`. Main-checkout `docket check`: valid, no errors; unrelated claimed-but-idle warnings for docket-4bo.13 and docket-lqi.9.

Ready for design choice. Implementation and interaction verification belong to the subsequent build, not this branch.
