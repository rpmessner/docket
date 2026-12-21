# Board and pull request card alignment

**Recommend Aligned.** Use the Board's existing outer left edge for every section heading and one 16 px right inset for the PR card controls. There is no meaningful second option: the reference edges already exist. Copy, section order, card height and actions stay the same.

## What caused the drift

- **Board:** In `board::map_heading`, the rows with status-column labels get `px_2()` (8 px on each side). Finished returns before that padding is applied. This puts Active and Outside epics 8 px right of the All chip's outer edge and the Finished heading. Aligned removes only the left padding. The status labels stay aligned with their counts.
- **Pull requests:** The Pictures button and approval receipt already share the card's 12 px right padding. The Changes disclosure sits inside a second 8 px padding on the evidence banner. The base fixture puts the three edges at **12 / 20 / 12 px** from the card's right edge. Aligned puts all three at **16 px**. The banner label and the body of the checklist keep their inner padding.

## Nearby designs

- **xg4.28 Board sections:** No visual conflict with **Ruled list** or **Inset rows**. Both can use the same heading edge, regardless of section order, Finished row treatment, or disclosure position. Apply the common inset to the headings in whichever renderer lands first.
- **xg4.35 PR card spacing:** No visual conflict with **Fitted**. This mockup leaves the empty band alone; Fitted removes the hidden Copy number row. Both touch `pulls/view.rs`, so check the combined header at the minimum pane width with Copy number visible and a Pictures button present. The Fitted pictures did not exercise that combination.

## Pictures

Native Docket in private headless Sway, with fictional Tide data. The 1198 × 820 pictures show both panes. At 658 × 820 the panes are shown separately. Each pair is **before, then Aligned**. Local folder: `~/dev/utils/alignment/.pi/design/docket-xg4.13`. See the [design pack](evidence/design-pack.md) for screen states and the full critique.

**Board and PR, 1198 dark** (`board-and-pr-1198-dark`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-and-pr-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-and-pr-1198-dark/aligned.png?raw=true

**Board and PR, 1198 light** (`board-and-pr-1198-light`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-and-pr-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-and-pr-1198-light/aligned.png?raw=true

**Board, 658 dark** (`board-658-dark`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-658-dark/aligned.png?raw=true

**Board, 658 light** (`board-658-light`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/board-658-light/aligned.png?raw=true

**PR, 658 dark** (`pr-658-dark`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/pr-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/pr-658-dark/aligned.png?raw=true

**PR, 658 light** (`pr-658-light`)

Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/pr-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5dfb01638c3a4799f2417aa26710a27f4d0bfd44/docket-xg4.13/pr-658-light/aligned.png?raw=true

## UX critique

The common edges make the Board sections easier to scan and remove the stagger on the PR without making the controls look interchangeable. Status columns, typography, density, copy, and emphasis stay put. The Changes background remains low contrast against its banner (1.09:1 dark, 1.08:1 light); the accent label and chevron still identify it. Leave control contrast to a separate pass. The pre-existing PR bottom band is intentionally visible in both versions.

## Review notes

- **Standards:** No open Critical or Important findings against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. The prototype modifies only the Board heading, local PR card and ready-checklist layout, uses existing widgets, and adds no lint exceptions. The fixture runs against private HOME, XDG and Wayland state. Not a production patch review.
- **Spec:** No open Critical or Important findings for this design round. Twelve native PNGs reproduce the original offsets and show the new edges at both sizes and in both palettes. The demo shows a ready-evidence PR with an approval receipt. Expanded checklist, minimum split-pane width, hover, focus, and action activation were not exercised. The raw question ID part of F22 is outside this ticket.
- **Risk:** Not triggered. No product persistence, wire format, public API, shared config, or concurrency changes.

## Verification and handoff

- Clean throwaway branch `design/docket-xg4.13-alignment` at `4d195edddb186083a4308e0f07a0862b0de53c05`. Build: `env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny nice -n 19 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` exited 0. No product code was merged or published. Only the coordinator published pictures.
- `scripts/prototype-alignment.py` ran each width and theme against the base and Aligned binaries. Inspected the renderings, sampled pixel edges in all pairs, and matched all 12 captured files to the pinned Git blobs. Scratch Sway and Docket processes exited. No preview or child test sessions; compile terminals `t3cj`, `t3cq`, `t3cs` exited.
- Main checkout `docket check --json`: `valid: true`, no errors, five unrelated warnings.
- No product gate for mockups. Recorded checks for HEAD `4d195edddb186083a4308e0f07a0862b0de53c05`:

```sh
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.13 --gate 'git diff --check HEAD^ HEAD' --gate '/usr/sbin/mise exec -- cargo fmt --all --check')
```

```text
check_gate docket-xg4.13: ok
gates design/docket-xg4.13-alignment: ok
```

Next: the owner picks the pictured alignment. If selected, apply it in a separate product build and check the combined layouts if xg4.28 or xg4.35 lands first.
