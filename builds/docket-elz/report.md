# docket-elz: Stage labels on graph nodes

Design mockups only. The options use the same synthetic Harbor release epic in Docket. Both show Review, Correct, Try it, Correct after an off-graph move, and Building without a stage log.

**Recommend Inline stage.** It leaves the full title row free and gives the stage a consistent position. Stage chip keeps a Building total on the map, but gives up title space on each node. At 80% zoom, the chip truncates even `Review customs import`.

## Options and changes

### Inline stage

1. **Graph stages** (`graph-stages`): the stage replaces Building in the top row. `Off graph` sits next to the stage.
2. **Epic map counts** (`epic-map`): one text breakdown by stage, with the off-graph subset after a divider.

Image: https://github.com/rpmessner/docket/blob/8b1139077a468e1f9c81d4a9426e3332724f3fa2/docket-elz/graph-stages/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8b1139077a468e1f9c81d4a9426e3332724f3fa2/docket-elz/epic-map/inline.png?raw=true

### Stage chip

1. **Graph stages** (`graph-stages`): Building stays in the top row with `Off graph` when applicable. The stage chip shares the title row.
2. **Epic map counts** (`epic-map`): Building total, one chip per stage, and a separate off-graph subset.

Image: https://github.com/rpmessner/docket/blob/8b1139077a468e1f9c81d4a9426e3332724f3fa2/docket-elz/graph-stages/chip.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8b1139077a468e1f9c81d4a9426e3332724f3fa2/docket-elz/epic-map/chip.png?raw=true

## UX critique

- **Hierarchy and typography:** Inline stage keeps the title first. Stage chip makes the stage easier to spot, but the chip and repeated Building label compete with the title. Both keep stage text legible at 100% and 80% zoom on the tested fixture.
- **Composition and density:** Both keep card and edge geometry unchanged. The map originally read as if off-graph builds were an extra stage. Both now separate the subset with a divider. Stage chip calls the unstaged count `no stage` to avoid two different `Building` counts.
- **Color:** Dark capture contrast is 11.57:1 for inline stage ink and 7.68:1 on the chip. Both use text for `Off graph`, not just color.
- **Affordance:** Inline reads as static status. Stage chips could look clickable, though they have no independent action. No new control in either option.
- Brand lens skipped: no mood, voice, or token document. No new workflow for heuristic evaluation. Full notes: `builds/docket-elz/evidence/design-pack.md`.

## Evidence and review

- `python3 scripts/stage-node-mockup.py` captured the real window in headless Sway. The 100% graph and map captures use the same data and geometry, and the 80% captures checked narrower nodes. All four PNGs matched the pinned `pr-assets` Git objects byte for byte. The script stopped both synthetic windows and its compositor. No child agents or desktop window.
- **Standards:** no Critical or Important findings for the throwaway diff against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. The mockup is opt-in and introduces no new workflow transitions. The disposable renderer uses the existing loop reader's JSON output, not a proposed production API.
- **Spec:** the captures cover both map treatments and all five requested building cases. Live refresh, production tests, metadata coexistence (`unblocks` and Go labels), compact zoom below 80%, light theme, and screen-reader text remain for the product build.
- **Risk:** no persistence or wire-format change. The mockup read the real parser against synthetic logs with trailing non-move events and an empty stage log. The captures show the last move, ignore the trailing event, and show Building for the empty log. No real ticket records changed.
- **Verification:** no formal gate was listed for the design round. `CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked`, the capture script, `command /usr/sbin/mise exec -- cargo fmt --all --check`, and `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD` passed. Main-checkout `docket check` returned `valid:true` with unrelated warnings.
- Throwaway HEAD `92974ab1dcc6839e0ea26d09ef86379ffe37526d` was committed before the asset-pin message. No later commit, code push, PR, or merge. Compile terminals `t333`, `t336`, and `t33b` exited.
