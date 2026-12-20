# docket-3gh: Map work in Work approvals

**Recommend Map section.** It names the map without suggesting that an agent is building it or that the work is stuck. Inline map work saves a section but puts map research under `In hand`. Both keep the total at 3 approved and leave only the ordinary stuck ticket under `Stuck · nobody on it`.

Design round only. [Design pack](evidence/design-pack.md). The prototype is committed as `a5f45e9ab2e50f7d7e3b06d28f56cee24ca7a59c` on `design/docket-3gh-map-ledger`. The worktree is clean. No product change was published or merged.

## Two findings

1. **Keep both actions.** The collapsed mockups hide `Remove Go` and `Move to Backlog`; they do not remove them. Open the map row's chevron to see the existing controls. I clicked `Remove Go` in Map section and `Move to Backlog` in Inline map work on the scratch ticket. In both cases the ticket left the Approved ledger and `docket show` reported `status: deferred` and no Go mark. For inherited Go, preserve the existing rule: `Move to Backlog` parks the child without removing Go from its epic. Keep the controls behind the chevron as on other In hand rows; no trip to the ticket reader should be necessary.
2. **The footer is today's copy; map work does not count.** `No coordinator is running … 1 approval is waiting` is about coordinator pickup, not whether a build is running. The plain stuck ticket was `unclaimed`; the research ticket was `map`, and the build already had a terminal. I cleared Go from just the stuck ticket. `ui state` then returned `coordinator_warnings: {}`, and `stalled --json` still reported the map and build. The existing footer truncates at 658 px; no change proposed here.

## Evidence

Native GPUI captures under headless Sway, not the desktop. The same fictional tickets appear at 1198×820 and 658×820 in both themes. Local images: `~/dev/utils/mapledger/.pi/design/docket-3gh`. All nine PNG blob IDs match the coordinator's pinned `pr-assets` tree.

Changes in order: `ledger-wide-dark`, `ledger-narrow-dark`, `ledger-wide-light`, `ledger-narrow-light`. `Map section` maps to `map-section.png` in all four; `Inline map work` maps to `inline-map.png` in all four. The first change has the shared before.

Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-wide-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-wide-dark/map-section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-narrow-dark/map-section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-wide-light/map-section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-narrow-light/map-section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-wide-dark/inline-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-narrow-dark/inline-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-wide-light/inline-map.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5d7d36ed7d60d1cc7d1486a43f77416677f7c61f/docket-3gh/ledger-narrow-light/inline-map.png?raw=true

## Review notes

- **Standards — ready for the design round.** Compared `793ad202...a5f45e9a`. No critical or important findings. The throwaway flag changes only the local ledger rendering. It reuses the existing row disclosure and approval actions and introduces no lifecycle states or new lints. Not a review of code for production.
- **Spec — ready for an owner pick.** Both options name the map in the collapsed row and distinguish Map, Building, and Stuck with text. Other rows keep their copy and controls. No coverage claimed for Far, missing-map fallbacks, or the ledger below its 610 px compact breakpoint; these were not part of the pictured fixture.
- **Risk — not triggered.** No persisted data, wire format, public API, shared config, or concurrency change.
- **UX critique.** Map section gives a clearer scan; Inline is denser. Fixed the original inline alignment to match Building and added vertical padding. The 12 px map attribution stays legible and uses neutral ink across themes. The entire summary underlines on hover, although the map name isn't a separate link; if that reads ambiguously, limit hover underline to the ticket title. See the pack for all lenses.

## Checks and remaining work

No final gate listed for this design round. `CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0 nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` exited 0. At the committed head, `/usr/sbin/mise exec -- cargo fmt --all --check` and `git diff 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD --check` exited 0. `docket check` reported `valid: true` with unrelated repo warnings. No browser or preview was started.

Scratch window probes and compositor stopped; no scratch Docket client remains. Herdr addresses for retire: `t38k`, `t38n`, `t38q`, `t38v`, `t391`, `t397`, `t39c`. Remaining: owner picks a treatment; a later build implements that design.
