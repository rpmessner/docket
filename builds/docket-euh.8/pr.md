## Summary

The standalone Questions view gets the Review desk footer: one filled answer button and ⋯ instead of four worded keys (your pick A: Review desk layout).

```diff
 question card footer
-  [Accept] [Send answer] [Ask for more evidence] [Not now] [Chat]
+  [Chat] [⋯]                                        [Accept]
+  after typing:                                     [Send answer]
+  ⋯  Accept the recommendation (with a draft) · Ask for more evidence · Not now
```

Tickets: docket-euh.8
Design: docket-euh.8 docket-q-e3c9db80032edb77 f142480f22f1f65e5834f28afa6e534883b1842c8fbad0e8575c2c62716ccc2b A: Review desk layout
Visual change: docket-euh.8/answer-footer: one filled Accept button; Chat becomes an icon beside ⋯
Visual change: docket-euh.8/typed-answer: Send answer replaces Accept once you type
Visual change: docket-euh.8/other-answers: Ask for more evidence and Not now move into ⋯, plus Accept the recommendation while there is a draft

## Try it

After install, run `docket ui send questions`. On a question card, type a draft and open ⋯: it offers Accept the recommendation, Ask for more evidence and Not now. Escape closes it and Down reopens it.

## Evidence

Captured: 57b6eaf58054de4c4b24e371c99c32762b642eb3 2d46d356f4d0e65c2a35bb489ae7650065eb2e64

Both sides come from regular builds in a private Sway session at 1600 × 1000, dark theme, with a made-up Harbor question, isolated Herdr and a stub forge. Main has no ⋯ here, so the before picture for other-answers shows the inline keys.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.8/answer-footer | ![before](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/answer-footer/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/answer-footer/build-after.png?raw=true) |
| docket-euh.8/typed-answer | ![before](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/typed-answer/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/typed-answer/build-after.png?raw=true) |
| docket-euh.8/other-answers | ![before](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/other-answers/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/other-answers/build-after.png?raw=true) |

Other states, after: the menu with a draft ![after](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/extras/build-alternatives-draft-after.png?raw=true), reopened by keyboard ![after](https://github.com/rpmessner/docket/blob/a693ada3ee10d9ba227b3f16f401a76d0f1cfc55/docket-euh.8/extras/build-alternatives-draft-keyboard-after.png?raw=true)

- Focused tests cover the wide and narrow splits, the stacked layout, Tab order and the saved outcome of each answer.
- In the native window, reopening ⋯ from the keyboard and choosing Accept the recommendation saved the recommendation, not the draft.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, and `docket check` passed.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Only the standalone Questions footer changes; what each answer records and the Review desk are unchanged. It already includes #670 and #671; docket-boo.6 (#672) touches nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
