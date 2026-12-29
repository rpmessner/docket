# Work approvals queue preview

**Recommendation: Separate hint.** Keep today's counts in the Queue value and put `If approved now: #3 in line` directly below. The owner can tell the forecast from the real queue without reading both as one sentence. The extra line costs 17 px per row with a preview.

- **Inline forecast** puts the conditional outcome first on the existing Queue line, followed by `Now:` and the current counts.
- **Separate hint** leaves the current Queue line intact and adds the conditional outcome below it in muted text.

The pictures show one ticket that could get a slot, one that would wait, one that stays blocked, and an approved ticket whose actual place stays #2. The two `would-wait` crops pair excerpts from the same screen. The [design pack](evidence/design-pack.md) lists the row copy and fallbacks. The local PNG folder is `.pi/design/docket-c9s.6/` in the design worktree.

## Preview proposal

Yes. `reading::read_with_collisions` computes on in-memory inputs and returns its proposed effects as data. The CLI, not the ranker, appends the journal and sends notices. Give the real eligibility and ranking logic a hypothetical approval for one ticket against the same settled snapshot that produced the live counts. Keep existing grants in that snapshot. Read whether the ticket got a simulated grant, its `Queued.place`, or why it could not enter. Discard all simulated effects. `Reading.free` is a machine-wide count, not proof that the row can get a slot. Keep current counts visible if the forecast lacks evidence rather than guessing a place. A design round that can join is not the same as work that cannot enter yet.

The direct version adds one in-memory machine-wide replay and rank per eligible row. It need not reread disk, Git, the forge, or Herdr per row. The current `queue()` also materializes every other job's `ahead` list, which takes quadratic work in the number waiting. Share prepared state across the snapshot and avoid those lists in a row-only projection. Measure before enabling previews for every row on every poll. For the implementation check, compare the preview with a real approval against unchanged inputs and verify that making the preview changes neither the journal nor the grant roster.

## Visual review

- **Inline forecast:** The card height and grid stay unchanged at both widths. `Now:` distinguishes live counts from the forecast, but both still have equal visual weight. The separate hint is easier to scan on a list of approvals.
- **Separate hint:** The same 12 px Geist text lines up with the counts. The 17 px detail line follows the epic detail rhythm. By the Law of Proximity it still reads as part of Queue. Muted ink is 4.89:1 on the light background and 6.47:1 on dark.
- **Both:** The actual approved place stays in the original form. The forecast uses neither a badge nor a grant color. Both keep Approve and Keep in Backlog unchanged. No clipping in the pictured rows. Custom palettes, wrapping on longer copy, and interaction states were not exercised.

## Review and verification

**Standards:** Only two throwaway `.pi` scripts changed against `f8e36412`. No product, journal, config, or lint changes. No Critical or Important findings.

**Spec:** All four row states at 1198 dark and 658 light. Both options have matched before crops. All 12 PNGs were inspected and the approved-row RGB pixels match across versions. Baselines came from native headless Sway captures on Compact lines at `7ebe351e`; the alternatives are raster mockups. No forecast logic, parity test, or performance benchmark ran in this design round.

**Risk:** No separate code axis required. No persistence, wire format, public API, shared config, or concurrency change. The later implementation still needs the checks above.

**Final gate:** The brief lists no gate commands for mockups. `git diff --check` passed at prototype HEAD `4b693631209aaf511fa60869f17283b53ac2d928`. The main-checkout `docket check` returned valid with no errors and 51 advisories. No scratch Sway or Docket process remains, and no test-agent sessions were started. The next step is the owner's option pick. The prototype branch is not for publication.

## Images

Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-1198-dark/inline-forecast.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-658-light/inline-forecast.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-1198-dark/inline-forecast.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-658-light/inline-forecast.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-1198-dark/separate-hint.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/slot-free-658-light/separate-hint.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-1198-dark/separate-hint.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0fdca56fd343d7a1c53ea9e46187faa730b99fe3/docket-c9s.6/would-wait-658-light/separate-hint.png?raw=true
