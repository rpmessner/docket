# Withdrawn questions: design round

**Recommend Ledger.** The flat row reads as history. When expanded, Recommended sits beside its option instead of repeating it in a separate callout. Grouping All and Withdrawn makes the two broad views easy to find. Preserve the Answered column guides in the real build; the pictures show the open design issue, not a finished layout.

[Design pack](evidence/design-pack.md) · Prototype `8d2d4bc354181707bfd61cdfcedcc44a85ff4af0` (throwaway branch; clean). Only the coordinator published the PNGs. No product code, PR, or preview was published.

## Options and changes

| Option | Compact | Expanded | Filter |
| --- | --- | --- | --- |
| **Inset** (`inset`) | Two lines inside a quiet outlined card; title over ticket, pill and date. | Same card opens with a separate neutral Recommended callout. | Withdrawn trails All at the end of the existing strip. |
| **Ledger** (`ledger`) | Flat row; title, ticket, pill and date on one line at the captured widths. | Details indent below the row; Recommended sits beside its option. | All and Withdrawn lead the filter strip as a pair. |

## Answers to the review findings

1. **“Answered (5)” versus “All (6).”** Decision 5 says All includes withdrawn questions in date order and the Answered tab count includes only answered questions. It does **not** specify an All badge count. The prototype reused the selected filter’s existing matching-row count: five answered plus one withdrawn. Both numbers are accurate, but adjacent numbers invite a comparison. My separate display suggestion is to show **All** without the numeric suffix, keeping **Answered (5)** unchanged. The pictures retain the convention; no copy change was made after capture.
2. **Ledger breaks the grid.** The title starts on the date guide while the withdrawal date moves to the far right. Keep the Answered title, ticket and chevron guides. Put the full “Withdrawn Dec 17” in the summary space or under the title where it needs more room. Let longer titles wrap rather than force the metadata off-screen. This is a recommendation for the real build, not a change made to the pictured option.
3. **Inset is more prominent than its neighbors.** The muted ink is not enough to offset the filled shape, full outline and taller two-line header. Ledger avoids that emphasis. If choosing Inset, use the same row divider as the adjacent answers and drop the fill and full outline while preserving the two-line grouping.

## UX critique

- **Hierarchy and composition, moderate:** Inset draws the eye too early; Ledger interrupts column scanning. Fixes above. Ledger’s indented context is easy to associate with the expanded row.
- **Density and type, minor:** Ledger avoids a duplicated recommendation and keeps the details in a single reading path. The status uses Docket’s 10.5 px pill token; keep the title at body size and test long titles and dates against the narrow column guides in implementation.
- **Color, no issue in the pictured states:** the muted status text meets 4.5:1 against its pill fill in both palettes; only the selected filter uses accent. The status has a text label and does not depend on hue.
- **Affordance, minor:** the closed chevron matches the existing drill-in arrow, so the down chevron and in-place expansion need to stay consistent. Use the full header as the disclosure target without making the status pill an independent control. Check keyboard disclosure and announcement in the real build.
- **Brand:** no brand lens applied; the repo has no mood, voice, or token file. The app’s existing theme, filters, pill and icons are visible in both options.

## Evidence

Native GPUI under an isolated headless Sway, using fictional Harbour data. At 1198 px the app uses a split desk; at 658 px it uses the narrow Decisions pane. The options are paired at each size and theme. The before picture uses today's Answered rendering with All selected. The before file was renamed at publication; the other paths match the worktree.

**Before — 1198 dark**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/compact-1198-dark/before.png?raw=true

**Compact — 1198 dark (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/compact-1198-dark/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/compact-1198-dark/ledger.png?raw=true

**Compact — 658 light (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/compact-658-light/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/compact-658-light/ledger.png?raw=true

**Expanded — 1198 dark (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/expanded-1198-dark/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/expanded-1198-dark/ledger.png?raw=true

**Expanded — 658 light (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/expanded-658-light/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/expanded-658-light/ledger.png?raw=true

**Withdrawn filter — 1198 dark (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/filtered-1198-dark/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/filtered-1198-dark/ledger.png?raw=true

**Withdrawn filter — 658 light (Inset, Ledger)**

Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/filtered-658-light/inset.png?raw=true
Image: https://github.com/rpmessner/docket/blob/403ea8b97319705a14399e6aea045096aa9e049f/docket-xg4.27/filtered-658-light/ledger.png?raw=true

## Review and checks

- **Standards — ready for design only:** reviewed against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. No Critical or Important implementation findings for a disposable fixture. Fixture and capture code are named as mockup-only; no lint suppression, public API, storage format or workspace policy change. Declined production virtualization, code shape and accessibility sign-off.
- **Spec — ready for owner choice, not merge:** the three requested states and before are pictured, with matching copy and no withdrawn answer controls. The live screenshot check clicked to expand, collapse and filter at both sizes, and verified that the tab still reads “Answered (5)”. Open visual findings are above. Not verified for production: Questions placement and waiting-for-evidence cases, zero answered or withdrawn items, filters across real record types, evidence navigation and keyboard interaction.
- **Risk — limited to the disposable branch:** no persistence, wire format, public API, shared config or concurrency change. Only the scratch process receives the prototype environment; its repository, home, state and Wayland socket are temporary. No scratch docket window remained on Hyprland or in headless Sway. No test-agent children; finished compile terminals: `t36t`, `t36w`, `t36z`.
- **Verification:** `nice -n 19 env CARGO_BUILD_JOBS=4 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` exited 0. `nice -n 19 python3 scripts/capture-withdrawn-mockup.py --output .pi/withdrawn-recheck` exited 0 with 13 frames and live-click/OCR assertions passing. The 13 published blobs match the local originals by Git blob ID. Post-commit `cargo fmt --all --check` via mise and `git diff <base>...HEAD --check` passed at `8d2d4bc3`; `docket check` in the ticket checkout returned `valid: true` with unrelated queue warnings. The brief lists no release gate for this design round.

**Remaining:** owner selects an option. Build the selected layout against real data and run the approved window acceptance checks. Do not integrate the prototype.
