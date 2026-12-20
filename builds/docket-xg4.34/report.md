# Narrow footer design round

I recommend **Two rows**. At 658px you can read where Docket looked for `hc`, why approved work is waiting, and what Check-ins does without hovering. The footer uses 28px more height when the long labels do not fit. With shorter labels at 1198px, both options leave the existing footer unchanged.

## What changed

The throwaway GPUI prototype reuses the real footer and controls. **One line** shortens text instead of cutting it mid-word. **Two rows** keeps the full Herdr status next to the stalled count and puts Check-ins, slot status and Set build limit below it. The actual fixture has three approved items and no `hc` in its isolated home or `PATH`. No product code was merged. The coordinator published only the pictures.

### One line tooltips and the spare space at 1198px

| At 658px | Full tooltip text |
| --- | --- |
| `Herdr: hc not found` | `Herdr's hc not found at ~/.local/bin/hc or on PATH for harbour-map. 3 approvals are waiting.` |
| `Running: unknown · Waiting for Herdr` | `Running: unknown · Approved work waits for Herdr` |
| Check-ins icon | `Check-ins: 0 enrolled` (also its accessible name) |

I hovered all three in headless Sway and saw the full text, including both places Docket looked for `hc`. At 900px and 1198px the Check-ins and slot labels are already shown in full.

At 1198px, the full Herdr diagnostic plus the full controls does not fit on one line. The prototype chooses between only two Herdr labels, so it goes straight to the shortest and leaves spare space. If One line is selected, use that space for an intermediate label: `Herdr's hc not found at ~/.local/bin/hc or on PATH`. Move only `for harbour-map. 3 approvals are waiting.` into the tooltip when the full label does not fit. Fall back to `Herdr: hc not found` only when the intermediate label also does not fit. The published mockup does not show that intermediate label.

## Evidence

Design pack: `builds/docket-xg4.34/evidence/design-pack.md`. PNG folder: `~/dev/utils/narrowfooter/.pi/design/docket-xg4.34/`. Option files: `one-line.png` and `two-rows.png`. The two `shared.png` files are references for both options. All 13 local PNG blobs match the pinned `pr-assets` commit.

1. Dark 658, before  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-658/before.png?raw=true
2. Dark 658, One line  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-658/one-line.png?raw=true
3. Dark 658, Two rows  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-658/two-rows.png?raw=true
4. Light 658, One line  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/light-658/one-line.png?raw=true
5. Light 658, Two rows  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/light-658/two-rows.png?raw=true
6. Dark 900, One line  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-900/one-line.png?raw=true
7. Dark 900, Two rows  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-900/two-rows.png?raw=true
8. Dark 1198, long status, One line  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-1198-long/one-line.png?raw=true
9. Dark 1198, long status, Two rows  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-1198-long/two-rows.png?raw=true
10. Light 1198, long status, One line  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/light-1198-long/one-line.png?raw=true
11. Light 1198, long status, Two rows  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/light-1198-long/two-rows.png?raw=true
12. Dark 1198, labels fit, shared  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/dark-1198-fits/shared.png?raw=true
13. Light 1198, labels fit, shared  
Image: https://github.com/rpmessner/docket/blob/20025500e85e26c96defef3e06b86b7648cbd3e7/docket-xg4.34/light-1198-fits/shared.png?raw=true

## Review findings

- **Standards:** No Critical or Important findings. The prototype switch lives in `view/prototype_footer.rs`; it reuses the footer's existing components, type sizes and tokens. No lint exceptions, and no changes to state machines.
- **Spec:** No Critical or Important findings for this mockup round. The 658px baseline reproduces both clipped labels. Neither proposal cuts a word at the pictured widths. The long combination adapts at 1198px too. ImageMagick reports zero differing footer pixels against the wide reference for both options in both themes when the original labels fit. The prototype's width allowances are for the pictured fixture, not production fit rules.
- **Risk:** No persistence, wire format, public API, shared configuration or concurrency changes. Scratch approvals apply only to the generated repository. The capture script uses private XDG paths and a private headless Sway socket, with no access to the live Herdr inventory.
- **UX critique:** Two rows wins on scan order and disclosure: the full warning and stalled count are together, and the slot status stays next to its control. The one-row footer takes less space, but the icon-only Check-ins and hidden search path cost discoverability. Neither proposal reduces the type size or relies on color alone. The build-limit outline measures 3.36:1 against the dark footer and 3.28:1 against the light footer. The existing Check-ins fill has little contrast with its background, especially in light mode. Keeping its label helps. No brand artifacts exist in this checkout.
- **Not verified:** Arbitrary widths below 658px, other status combinations, keyboard-only access to tooltip detail, or menu activation. A product build needs to measure the actual labels and controls, cover the full supported width range, and check keyboard behavior before shipping either option.

## Final checks and remaining work

Throwaway commit: `185f8e5a1cb0ad28445683fbb6321f7ece32bdeb`. The worktree is clean. No product gate was required. Closeout recorded these checks against that HEAD:

1. `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD`
2. `/usr/sbin/mise exec -- cargo fmt --all --check`
3. `python3 -m py_compile scripts/prototype_narrow_footer.py`

Output: `check_gate docket-xg4.34: ok` and `gates design/docket-xg4.34-narrow-footer: ok`. `docket check` in the main checkout returned valid with unrelated warnings. A fresh `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` completed without warnings. I reran `scripts/prototype_narrow_footer.py` with a scratch output folder after the final commit to preserve the published set. It captured all widths and printed four zero-difference wide footer comparisons.

The headless compositor and app processes exited. No interactive pi test sessions were started. Finished compile terminals: `t382` (initial cache-copy miss), `t383` (baseline build) and `t388` (first prototype build).

The owner still needs to pick an option. Retire this branch after the picture round; the selected layout belongs in a separate product build.
