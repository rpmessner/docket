# docket-nwi.19: Project order mockups

**Recommend Labeled buttons.** “Move up” and “Move down” say what happens without a tooltip. Pick **Arrow pair** if keeping more room for long project names matters more. In both mockups the place sits to the left of the project name and the move controls sit beside Park and Pin.

[Design pack](evidence/design-pack.md) · Local PNGs: `~/dev/utils/projorder/.pi/design/docket-nwi.19/`. The coordinator published only the images. Prototype commit `32969fba4a926a2d8a495473196af13f12238a32` stays on the throwaway branch.

## Pictures

Change order for both options: `numbered`, `first-last`, `unlisted`, `error`.

### Labeled buttons (`labeled-buttons`)

1. `numbered`: Places 1–3; both controls enabled on the middle row.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/numbered/labeled-buttons.png?raw=true

2. `first-last`: First row's Move up and last row's Move down are disabled.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/first-last/labeled-buttons.png?raw=true

3. `unlisted`: Aurora appears after the numbered projects, with no place number.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/unlisted/labeled-buttons.png?raw=true

4. `error`: The save failure appears directly below Birch.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/error/labeled-buttons.png?raw=true

### Arrow pair (`arrow-pair`)

1. `numbered`: Places 1–3; both arrows enabled on the middle row.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/numbered/arrow-pair.png?raw=true

2. `first-last`: First row's up arrow and last row's down arrow are disabled.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/first-last/arrow-pair.png?raw=true

3. `unlisted`: Aurora appears after the numbered projects, with no place number.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/unlisted/arrow-pair.png?raw=true

4. `error`: The same save failure appears directly below Birch.

Image: https://github.com/rpmessner/docket/blob/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9/docket-nwi.19/error/arrow-pair.png?raw=true

**Same in both, no separate pictures:** One unparked project shows place 1, Park and Pin, with no move controls. The Parked group keeps its heading, row and Bring back button, with no number or move controls.

## UX critique

- **Both options:** The footer hint “↑ ↓ Move” means moving the selection, but next to reorder controls it can read as a reorder shortcut. Suggest **“↑ ↓ Select row”**. Neither mockup alters the copy. The error sits with its row and is legible without relying on color.
- **Labeled buttons:** No ambiguity about the action, but two labels per row take more width and draw attention from project names. Check long project names at the minimum supported window width in the product build.
- **Arrow pair:** More room for project names; the arrows are less explicit and repeat the footer’s symbols. Keep the full action names in tooltips and accessible labels if picked.
- **Fixed in the evidence:** Reframed the unlisted and error pictures so the tab strip and panel footer are fully visible. See the design pack for the lens-by-lens review.

## Evidence and review

- Headless Sway rendered 10 real 1198×760 GPUI windows with made-up projects and isolated config. Used `nice -n 19 env CARGO_BUILD_JOBS=4 RUSTC_WRAPPER=sccache /usr/sbin/mise exec -- cargo build --locked -p docket-cli` and `nice -n 19 python3 .pi/order-capture/capture.py`; build and capture exited 0. The single-project images matched pixel-for-pixel, as did the Parked subregion across each pair. All capture PIDs exited. Herdr build terminals: `t334`, `t338` (both finished).
- `gh api repos/rpmessner/docket/git/trees/8efb464700d1d086e5a3b8fe97a849cd6c4adaf9?recursive=1` found all eight paths; every blob ID matched local `git hash-object`.
- **Standards:** Ready for a throwaway mockup; scoped to the existing picker and control kit, with the new rendering gated by the fixture environment variable. `cargo fmt --all --check` and `git diff --check 793ad202...HEAD` passed at `32969fba`.
- **Spec:** Ready for a pictured pick. No known missing visual state. The fixture does not save or reorder the Go queue. Save/retry, keyboard interaction, filtering, long names and other window widths are not product-verified.
- **Risk:** Not applicable to this diff; it adds no persistence, public API, wire format, shared config or concurrency. No product gate listed for this mockup round. Main-checkout `docket check` was valid with no errors and unrelated warnings.

Next: ask for the pictured choice, then implement and verify immediate save, failure recovery, and ranking on the next Go queue read. No product preview or Try it for this design-only round.
