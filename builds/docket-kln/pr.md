## Summary

Tickets: docket-kln
Design: docket-kln docket-q-7579f183c0cfe2dc "A: compare both on the card" (your pick; a choice question from before pictured design records existed, so there is no proposal hash)
Visual change: docket-kln/design-card: a design question on the Questions tab now shows its options stacked on the card, each with named changes, Before and After pictures and its own Pick button.

This is the screen that lets you approve a design by looking at it: the build you picked, layout A.

```text
Design question card
  View N images                 opens the slideshow; switch option, step through changes; closing answers nothing
  Option (one block each)
    change name | Before | After      click a picture to enlarge
    [Pick <option>]                   records your pick and approves that exact proposal
  Neither / written answer            never approves, whatever the text says
  Change answer                       clears the approval
  a picture that fails to load        "Image unavailable" + Retry; an option with a missing picture cannot be picked
  a proposal replaced by a newer one  stays readable, cannot be answered
```

## Try it

After this is installed, the next design question an agent files with pictured options shows up like the captures below; until one is filed there is nothing on your screen to try. I will file the next design pass this way so the first real one is yours to judge.

## Evidence

Captured: 7e7fbd33e84bcff310ca1537250123953204649d 6187a69 (offscreen renders, made-up data, current colours; the Herdr look is a separate pull request).

| Change | Before | After |
| --- | --- | --- |
| docket-kln/design-card, 658 wide, at rest | ![before](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/before/offscreen-fixture-658-resting.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-resting.png?raw=true) |
| docket-kln/design-card, 1198 wide, at rest | ![before](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/before/offscreen-fixture-1198-resting.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-resting.png?raw=true) |

States that did not exist before (new):

| State | 658 | 1198 |
| --- | --- | --- |
| Options open | ![open](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-open.png?raw=true) | ![open](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-open.png?raw=true) |
| Slideshow | ![slideshow](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-slideshow.png?raw=true) | ![slideshow](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-slideshow.png?raw=true) |
| A picture failed to load | ![failed](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-failed.png?raw=true) | ![failed](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-failed.png?raw=true) |
| Answered | ![answered](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-answered.png?raw=true) | ![answered](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-answered.png?raw=true) |
| Replaced by a newer proposal | ![superseded](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-658-superseded.png?raw=true) | ![superseded](https://github.com/rpmessner/docket/blob/4899d8e8ea0c557443abad86b0806fba9e686ed5/docket-kln/after/offscreen-fixture-1198-superseded.png?raw=true) |

- Rendered click tests at both widths: Pick approves immediately; Change answer clears it; Neither and a written "yes" do not approve; closing the slideshow answers nothing; a failed picture blocks only its own option and Retry restores it.
- `scripts/gate.sh` exits 0 at this head, which includes the approval cutover.

**Not verified:**
- Pictures were served by a test fixture, not real GitHub.
- How it looks in the Herdr look: to be rechecked when that lands (card frame, pills, button and error colours, wrapping).
- The sample pictures are small placeholder drawings, so the previews look emptier than real screenshots will.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Questions tab only, and only for design questions; ordinary questions, pull requests and Your steps are untouched. The screenshot viewer gains an optional toolbar that other callers do not use.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
