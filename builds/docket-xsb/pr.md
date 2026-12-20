## Summary

Tickets: docket-xsb
Design: docket-xsb docket-q-8b1e62c510256939 9097628ab32509087d1a5f4be926f6de6042523dc5927f28d594f81f717210cd Separate filled
Visual change: docket-xsb/light-1198: in light, Ask for more evidence and Not now get a rounded outline, neutral fill and a 6 px gap, matching Send answer.
Visual change: docket-xsb/light-658: the same at 658 wide; no label wraps or clips.

In light theme, the question card's secondary buttons lost their edge and read as plain text. They now look like separate buttons. Dark is unchanged.

```diff
 open question card, light
-  Ask for more evidence  Not now          (no visible edge)
+  [Ask for more evidence] [Not now]       (outline + neutral fill, 6 px apart)
 dark, set-aside cards                      unchanged
```

## Evidence

Made-up question (a harbour map legend), light.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 5dde37c7debccf8c2447e7189a48b4b328bdf12c

| Change | Before | After |
| --- | --- | --- |
| docket-xsb/light-1198 | ![before](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/light-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/light-1198/after.png?raw=true) |
| docket-xsb/light-658 | ![before](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/light-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/light-658/after.png?raw=true) |

**Extends the pick:** open question cards from another machine use the same card and had the same missing edge, so they get the same fix (coordinator's call). Remote card, light, 1198, before and after:

![before](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/remote-light-1198/before.png?raw=true) ![after](https://github.com/rpmessner/docket/blob/3d0ef88183f7095c6b49967073e394a155714a7d/docket-xsb/remote-light-1198/after.png?raw=true)

- **Before:** `secondary_actions_at_rest` failed on the tip: both light tests found no card-like edge.
  **After:** the local button crops differ from the picked pictures by zero pixels; both buttons measure 3.22:1 against the card in all three light views. The five response tests (click and keyboard) pass.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 5dde37c7 on base 9d4c274f.
- **Not verified:** hover and focus weren't compared visually; the remote picture uses a fixture, not a paired machine.

## Merge Danger

**Door:** two-way

**Blast Radius:** question cards

Renderer only; labels, order and what each button does are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
