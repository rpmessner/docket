# docket-7h9 design round

**Pick Code below diagram.** One click expands the original Mermaid code without hiding the diagram. The alternative puts a more visible control above the diagram, but swaps out the diagram while you inspect the code.

[Design pack](evidence/design-pack.md) · [Renderer research](../../notes/2026-12-20-research-mermaid-renderer.md)

## Renderer recommendation

Use pinned `mmdc` in a supervised background child and display its bounded PNG in GPUI. This meets the existing CLI fidelity requirement without a WebView in Docket, at the cost of shipping or provisioning Node and headless Chromium. Decide package distribution before implementation. The official Mermaid 13 headless SVG command is lighter but would change the parity reference; the native Rust `merman` option saves the JS/browser runtime but has no demonstrated parity on Docket’s corpus.

**Yes, the recommended renderer repeats the sequence actors at the bottom with default settings.** A direct run of `mmdc` on the same fixture produced two `actor-bottom` rectangles and two occurrences each of Depot and Courier. The published mockups deliberately set `mirrorActors: false` to shorten the screenshots. Do not carry that override into the product. Add the mirrored actors to the default-settings parity fixture.

## Options and pictured changes

`toggle.png` = **Code toggle** (diagram swaps to source). `disclosure.png` = **Code below diagram** (diagram remains visible). Each change shares its `before.png`. Publication folder: `~/dev/utils/mermaid/.pi/design/docket-7h9`.

**Code toggle — drawn-wide** · Flowchart, state and sequence diagram at 1198 dark.

Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-wide/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-wide/toggle.png?raw=true

**Code toggle — drawn-narrow** · Same fixture at 658 light.

Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-narrow/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-narrow/toggle.png?raw=true

**Code toggle — code-open** · Flowchart source after one click at 1198 dark.

Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/code-open/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/code-open/toggle.png?raw=true

**Code toggle — fallbacks** · Drawing, too large, and parse error with visible source, at 658 light.

Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/fallbacks/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/fallbacks/toggle.png?raw=true

**Code below diagram**, same four changes in order (shared before images above).

Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-wide/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/drawn-narrow/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/code-open/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/886c0c097fc660c38941da54afafaacbb3a7e175/docket-7h9/fallbacks/disclosure.png?raw=true

## Evidence and checks

- `nice -n 19 node crates/docket-window/src/mermaid-mockup.mjs` exited 0: 12 PNGs, real `mmdc` diagram output, malformed fixture rejected, no clipped final section or horizontal page overflow, and keyboard-initiated source reveal exercised in both options. `magick identify` confirmed the four capture sizes. The before views reconstruct the current GPUI code styling rather than capture a product window.
- TLC: 33 states, 96 steps, five invariants and deadlock check passed. All three Mermaid blocks in the design pack rendered with Mermaid 13’s official CLI. The generated lifecycle chart is embedded as Mermaid; the separate Pele SVG export was refused (below).
- `node --check crates/docket-window/src/mermaid-mockup.mjs` and `git diff --check 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD` exited 0. `docket check` in the main checkout reported `valid: true` with unrelated repo/ticket warnings.
- Throwaway HEAD: `e7fadc59f2e2eed890efdfebab8ecebf5468871f`. Final gate list: none (brief says “No gate”); no `closeout.py gate` record, no product build or deployment, no test-agent sessions. Headless tooling terminals `t45g`, `t45r`, `t45t`, `t45w`, `t45y` all exited.

## Review

- **Standards:** base diff contains only the throwaway mockup under the reader source tree, with no new Rust code, dependencies or product routes. No Critical or Important findings. Declined production state-machine implementation; proposed transitions are in the checked model and design pack.
- **Spec:** both controls, both widths/themes, all diagram families and requested states are pictured. Fixed narrow state text, dark node glows, translucent edge labels, literal code arrows and clipped compositions before publication. Minor trade-offs remain: a disclosure after a tall diagram may be below the viewport; the toggle’s reserved space can outlast short source. Full findings are in the design pack. Declined live GPUI behavior; this was mockups only.
- **Risk:** no persistence, wire format, public API, shared config or product concurrency changes. Renderer packaging, default parity, job cancellation and responsiveness are implementation checks, not claims of this round.

## Guard refusal

Separate Pele SVG export was blocked with `BLOCKED: Owner action or unclear target: ask the owner through a docket question.` No workaround was used. Exact refused command:

```sh
node --input-type=module -e 'import {readFileSync,writeFileSync} from "node:fs";import {render} from "./.pi/mermaid-tools/node_modules/pele/dist/pele.js";const chart=readFileSync(".pi/mermaid-model/check/chart.mmd","utf8");const {svg}=await render(chart,{limit:1_000_000,outputLimit:8_000_000,maxEdges:10_000}); if(!svg?.includes("<svg"))throw Error("Pele returned no SVG");const style=`<style>.pele .blue rect{fill:#c3e0ff}.pele .teal rect{fill:#bfe3df}@media(prefers-color-scheme:dark){.pele{--pele-bg:#1f1f1f;--pele-fg:#f5f5f5;--pele-line:#939393;--pele-muted:#acacac;--pele-surface:#121212;--pele-surface-alt:#2c2c2c;--pele-border:#4e4e4e}.pele .blue rect{fill:#1b3857}.pele .teal rect{fill:#174641}}</style>`;writeFileSync("~/dev/utils/docket/builds/docket-7h9/evidence/reader-state.svg",svg.replace(/(<svg[^>]*>)/,`$1${style}`));console.log(`Pele statechart: ${svg.length} chars`);'
```
