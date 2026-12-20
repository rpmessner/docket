# docket-xsb design round: Light-mode question buttons

I recommend **Joined outline**. It gives both secondary actions a visible edge, keeps them grouped as in dark mode, and does not add visual weight to either action. **Separate filled** makes the two targets more distinct, but the two filled secondary buttons look heavier than the primary **Send answer**. Nothing was merged. The coordinator published only the pictures.

## Evidence

Design pack: `builds/docket-xsb/evidence/design-pack.md`. Local pictures: `~/dev/utils/xsbbuttons/.pi/design/docket-xsb/`.

Options: **Joined outline** (`joined-outline`), **Separate filled** (`separate-filled`). Each option has **Light 1198** (`light-1198`, split desk) and **Light 658** (`light-658`, Decisions pane).

1. Baseline, Light 1198  
Image: https://github.com/rpmessner/docket/blob/ca5bfd8ea5419e2a04df70b6f27edfa16ccbe32b/docket-xsb/light-1198/before.png?raw=true
2. Joined outline, Light 1198  
Image: https://github.com/rpmessner/docket/blob/ca5bfd8ea5419e2a04df70b6f27edfa16ccbe32b/docket-xsb/light-1198/joined-outline.png?raw=true
3. Joined outline, Light 658  
Image: https://github.com/rpmessner/docket/blob/ca5bfd8ea5419e2a04df70b6f27edfa16ccbe32b/docket-xsb/light-658/joined-outline.png?raw=true
4. Separate filled, Light 1198  
Image: https://github.com/rpmessner/docket/blob/ca5bfd8ea5419e2a04df70b6f27edfa16ccbe32b/docket-xsb/light-1198/separate-filled.png?raw=true
5. Separate filled, Light 658  
Image: https://github.com/rpmessner/docket/blob/ca5bfd8ea5419e2a04df70b6f27edfa16ccbe32b/docket-xsb/light-658/separate-filled.png?raw=true

Captured the live GPUI window with `docket ui shot` in headless Sway. The window ran with isolated XDG directories and a made-up harbour-map question. The baseline came from `793ad20291e89ba9098e58b966c2a83f140f1ef5`. Both design options came from `d7d9eb81ad3914151c5ddf8d37e63281cb63be28`.

| Design | Width | Ask for more evidence edge vs card | Not now edge vs card |
| --- | ---: | ---: | ---: |
| Before | 1198 | 1.02:1, fill only | 1.02:1, fill only |
| Joined outline | 1198 | 3.22:1 | 3.22:1 |
| Joined outline | 658 | 3.22:1 | 3.22:1 |
| Separate filled | 1198 | 3.22:1 | 3.22:1 |
| Separate filled | 658 | 3.22:1 | 3.22:1 |

`python3 target/xsb/verify.py` sampled flat edge pixels from each light PNG. Both options use `#7c7f8c` against `#e5e7ec` at rest, the same edge as **Send answer**. The verifier also compared dark whole-window frames against the base using ImageMagick. Both options had zero differing pixels at both widths. No dark pictures were published.

## Review findings

- **Standards.** No Critical or Important findings. Only `crates/docket-window/src/questions/cards.rs` changed. The prototype reuses `Theme::control_border()` and the existing Rail button faces, with no new lint exceptions or shared theme changes. The environment switch is for the throwaway branch, not product code.
- **Spec.** No Critical or Important findings. Both light pictures meet the 3:1 edge requirement for each action, the labels fit, and dark frames are unchanged. No copy, answer handling, or ticket state changes.
- **Risk.** Not triggered. No persistence, wire format, public API, shared config, or concurrency changes.
- **UX critique.** Both options resolve the missing affordance. Joined outline uses one boundary and a divider, so the pair stays distinct from the neighboring chat button at 658. Separate filled has clear individual targets but gives them more visual weight than **Send answer**. Choose Joined outline to preserve the hierarchy. Neither option changes the type or adds information. The unchanged footer clips status text at 658; leave it out of this change.
- **Not verified.** Hover, keyboard focus, response submission, and other light palettes. The brief covers the open question at rest.

## Final checks and remaining work

No product gate was listed for this mockup round. At HEAD `d7d9eb81ad3914151c5ddf8d37e63281cb63be28`, the capture verifier, `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD`, and `/usr/sbin/mise exec -- cargo fmt --all --check` exited 0. `docket check` in the main checkout reported valid with unrelated warnings. The worktree is clean. All scratch compositor and window PIDs exited. No interactive test sessions were started; the finished compile terminals were `t35q` and `t35s`.

The owner still needs to choose a pictured option. Keep the commit on the throwaway branch; the selected treatment belongs in a separate product build.
