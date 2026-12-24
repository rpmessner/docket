# Backlog by epic: design round

**Recommend B, Epics first.** Pier accessibility has two new tickets and one kept ticket. B shows all three under one heading and one count. A preserves the New queue at the top, but splits Pier and the unparented tickets across two sections.

- **A · Sections first.** Keep **New, not decided** and **Kept in Backlog** as the main sections, with counted epic headings that fold by chevron.
- **B · Epics first.** Give each epic and the **No epic** group one heading, with **Hide tickets** or **Show tickets** beside the count and status on each row.

Both options turn ys4's parked-epic card into the heading. **Bring back epic** remains the only group action, stays visible when folded, and appears on Harbor but not on Pier. Row actions stay on tickets. The brought-back frame pictures Undo for the restore itself. That's a proposal, not ys4's existing Board Undo for parking.

Design pack: `~/dev/utils/docket/builds/docket-1ph.14/evidence/design-pack.md`.

## Evidence

Source folder: `~/dev/utils/docket-worktrees/docket-1ph.14-backlog-epics/.pi/design/docket-1ph.14`. All nine images pair native 1198 px dark and 658 px light captures, cropped to Backlog. The same fictional fixture starts with nine Backlog entries and ends with five. The three parked Harbor children and their epic leave; the separately approved child was outside Backlog throughout. Pier and the two unparented tickets remain.

**Expanded / Before:** Today's flat New and Kept lists.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/expanded/before.png?raw=true

**Expanded / A · Sections first:** Counted groups under New and Kept; Harbor's three children are visible with **Parked with epic** as their only row status.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/expanded/sections-first.png?raw=true

**Folded / Before:** The current list has no fold; the pixels match the expanded baseline.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/folded/before.png?raw=true

**Folded / A · Sections first:** Harbor's chevron points right and hides its children. Count and **Bring back epic** stay in Kept.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/folded/sections-first.png?raw=true

**Brought back / Before:** The equivalent single-ticket actions leave a flat list with no group Undo.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/brought-back/before.png?raw=true

**Brought back / A · Sections first:** An Undo receipt sits above the surviving New and Kept sections.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/brought-back/sections-first.png?raw=true

**Expanded / B · Epics first:** One heading per epic, one **No epic** group, and **Hide tickets** beside each count.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/expanded/epics-first.png?raw=true

**Folded / B · Epics first:** **Show tickets** replaces **Hide tickets** next to Harbor's count; the restore action stays separate.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/folded/epics-first.png?raw=true

**Brought back / B · Epics first:** The same Undo receipt sits above the intact Pier and **No epic** groups.

Image: https://github.com/rpmessner/docket/blob/074ec91500808f596be3d2b0e0f442670eb65548/docket-1ph.14/brought-back/epics-first.png?raw=true

## Review notes

- **UX critique.** A is easier to scan for undecided work, but the repeated headings split the epic task and the chevron needs a full heading-sized hit target. B keeps the epic action near the top and says what folding does. Both use native type, colors, and row buttons. At 658 px the header controls and counts fit. After review, both now show each row status once, put the date next to the badge once, and drop the repeated cascade note. The light badges depend on their text, not the hue. Verify title wrapping, badge and focus contrast, and focus return in the real build. The pack has the lens-by-lens critique.
- **Standards.** The throwaway renderer is isolated in `backlog/grouping_mock.rs`. In `backlog.rs` the unset-layout path keeps the original flat render. The capture script uses private Sway and a temporary repo. Frozen frames do not add live transitions. No open Critical or Important findings for a mockup.
- **Spec.** Verified both structural options, all three frames, both widths, and the current flat render. Sections first intentionally repeats Pier when its children span statuses; that is the reason not to choose it for a one-heading Backlog. The group controls and receipt are painted only. No product behavior or unrelated layout was changed.
- **Risk.** Not triggered by the diff: no persistence, wire format, public API, shared config, or concurrency change. A real Undo for bring-back must refuse stale records and reverse only what the successful restore changed. For the later build, add a row-render check that rejects the planted duplicate `Kept 2026-12-22` plus `Kept` badge and accepts a single `Kept` badge plus `2026-12-22`. No ticket was filed from the build.

## Verification and handoff

Throwaway HEAD `09f238de4bf53a91e38e1874783c30f7517aa6f8`, based on `f8e364126ac4675e58befc9342632ba623d49a88`. The brief lists no final gate for a design round; there is no passing `closeout.py gate` record to report. The focused commands were:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli
python3 scripts/backlog_grouping_mock_capture.py target/debug/docket --raw .pi/raw-1ph14-copy --pairs .pi/design/docket-1ph.14
nice -n 19 /usr/sbin/mise exec -- cargo fmt --all --check
git diff --check f8e364126ac4675e58befc9342632ba623d49a88...HEAD
```

Final build and capture exited 0. The fixture asserted the exact Backlog membership before and after the equivalent single-ticket actions. ImageMagick read all nine pairs and found zero pixel differences between the two unchanged flat-list baselines. Main-checkout `docket check` reported zero errors and existing ticket warnings. TLC explored 12 states and 18 steps with no broken rules in the design model. No live group Undo, keyboard behavior, or partial restore was verified by the mockups. No tests or preview were required.

No child agents ran. Command terminals `t6qh`, `t6qn`, `t6qt`, `t6qw`, `t6qz`, `t6r0`, `t6r5`, and `t6r8` have exited. The initial build raced creation of the mock module, and the initial capture stopped on incomplete scratch fixture copy; both were corrected before the final run. The final capture's recorded Sway and Docket PIDs are gone. No owner window was opened or driven. The next step is the owner's layout pick; do not merge the prototype.
