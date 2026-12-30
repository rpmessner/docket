## Summary

Home cards and `docket ticket-state` now show how long a ticket has been in its stage and which fix round it is on, on the status line under the title.

```text
status line = stage word [· round] [· time in stage]
  Building · 2 min
  Fix round 3 · 4 h
  Building                 # no record: leave unknown facts out
time in stage starts at
  the stage entry's saved time            # new stage → restarts
  or the round's numbered brief time      # new round, same stage → restarts
  or a round change Home saw itself
  else none                               # cold read: "Fix round 4", no time
narrow card → the ticket number gives way first; hover still offers Copy number
```

Fixes the stale age: on main, a new fix round inside the same stage kept the old stage's age ("4 h").

Tickets: docket-boo.10
Design: docket-boo.10 docket-q-5fd6ac5447c7ae53 5802a36d99d46edc901de761b7d351970acf06bcae3c361254463f5d04495039 A: on the status line
Visual change: docket-boo.10/wide: status line reads stage, fix round and time in stage
Visual change: docket-boo.10/narrow: on narrow cards the ticket number gives way before the status line

## Try it

Open Home with a fix round running, then open the review desk to narrow the cards. Each Building card reads `Fix round N · <time>` or `Building · <time>`; narrow cards drop the ticket number, and hovering still offers Copy number. Run `docket ticket-state` in the same project to see the same facts.

## Evidence

Made-up Harbor data in a private Sway session, release builds, 1600 × 1000, same theme and isolated Herdr and forge stub on both sides.

Captured: a363939e707d7530ed7be5bd960c0ed073130363 6ccbf063d09d08ca10b9462672201a32e7848e90

| Change | Before | After |
| --- | --- | --- |
| docket-boo.10/wide | ![before](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/wide/build-after.png?raw=true) |
| docket-boo.10/narrow | ![before](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/narrow/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/narrow/build-after.png?raw=true) |

Other states, after: a new fix round restarts the time ![new round](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-new-round.png?raw=true) · the round counter ticks without a new stage entry ![round ticks](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-round-ticks.png?raw=true) · another write in the same round keeps the clock ![same round edit](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-same-round-edit.png?raw=true) · a new stage restarts ![new stage](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-new-stage.png?raw=true) · a cold read with no timing evidence shows the round without a time ![cold round](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-cold-round-wide.png?raw=true) · narrow card hover ![copy hover](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-copy-hover.png?raw=true) and copied ![copied](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-after-copied.png?raw=true).

With main's machine holds (#681) beside the status lines: ![machine hold](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-machine-hold-wide.png?raw=true) · main before a new round: ![main new round](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-before-new-round.png?raw=true)

Known, not from this change: the Copy number tooltip is drawn under the next lane, so part of the Finishing up heading shows through. Main does the same at the same hover (every pixel in the crop matches): ![main copy hover](https://github.com/rpmessner/docket/blob/b6a9c90427bf74a3694e60634807a881c811263f/docket-boo.10/extras/build-before-copy-hover.png?raw=true). Filed separately.

- The command reproduced the stale four-hour age on main; the new regression test passes on the branch.
- All 2,802 Rust tests passed after merging #681 and #683. Formatting, the no-desktop build, `cargo deny`, the lint floor, the text guard, script tests and `docket check` passed.
- `scripts/gate.sh` stops at Clippy on Rust 1.101.0 with the same eight findings as main, none in changed files (fixed separately by docket-cc1); the later gate steps were run by hand.

## Merge Danger

**Door:** two-way. Display only, plus reading the existing build records; nothing new is written.

**Blast Radius:** small. Home's Building cards and `docket ticket-state` output.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
