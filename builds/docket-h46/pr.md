## Summary

Tickets: docket-h46
Design: docket-h46 docket-q-7247774ff02dfc25 d0e50808ea6abb3c8ebc52b26ef349a1e9a310016e527519c9c689ea0ca5d468 Stack when narrow
Visual change: docket-h46/narrow: the screenshot viewer gains a Single / Paired switch; in a narrow window Paired shows Before above After.
Visual change: docket-h46/wide: in a wide window Paired shows Before and After side by side across the whole panes area.

You asked for before and after couplets when looking at approval screenshots, as an option. This is that option.

```text
Screenshot viewer
  [Single] [Paired]      Single is the default; your choice is remembered across launches
  Paired
    wide window          Before | After side by side, using the whole panes area
    narrow window        Before above After (your pick)
    ← →                  one change at a time; zoom and pan apply to both pictures
    a change with no Before      shows After alone, marked new
    pictures that cannot be paired   falls back to Single and says why (your saved choice is kept)
  Design questions       an option's change with exactly two pictures is shown as Before / After
```

Pairs come from the Before / After table in the pull request description, which is the format every build already uses.

## Try it

After this is installed: Decisions, Pull requests, View N screenshots on a pull request that has a Before / After table, then choose Paired. Resize the window between narrow and wide, use the arrow keys, press Esc and reopen: it should still be on Paired.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 539b3f3b130f09ee211d88b70226a17ebd1fb230 (offscreen renders, made-up data, current colours).

| Change | Before | After |
| --- | --- | --- |
| docket-h46/narrow | ![before](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/before/offscreen-fixture-658-pull-single.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-658-pull-paired.png?raw=true) |
| docket-h46/wide | ![before](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/before/offscreen-fixture-1198-pull-single.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-1198-pull-paired.png?raw=true) |
| docket-h46/narrow (design question) | ![before](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/before/offscreen-fixture-658-design-single.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-658-design-paired.png?raw=true) |
| docket-h46/wide (design question) | ![before](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/before/offscreen-fixture-1198-design-single.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-1198-design-paired.png?raw=true) |

New states:

| State | 658 | 1198 |
| --- | --- | --- |
| A change with no Before | ![new](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-658-pull-new.png?raw=true) | ![new](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-1198-pull-new.png?raw=true) |
| Cannot be paired | ![fallback](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-658-pull-fallback.png?raw=true) | ![fallback](https://github.com/rpmessner/docket/blob/0a76868cdb998fb7891e8e4b07d65ffc096d6bb3/docket-h46/after/offscreen-fixture-1198-pull-fallback.png?raw=true) |

- Rendered tests at both widths cover switching modes, arrow navigation, the remembered choice, the new and fallback cases, and that switching a design option while paired never answers the question.
- `scripts/gate.sh` exits 0 at this head, which includes the design question card (179).

**Not verified:**
- Pictures were served by a test fixture, not real GitHub.
- How it looks in the Herdr look: to be rechecked when that lands (toolbar and overlay placement).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The screenshot viewer and one small remembered-preference file. Single mode is unchanged and remains the default.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
