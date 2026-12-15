## Summary

Visual change: a pull request card that has screenshots now shows a **View N screenshots** button in its top right corner while resting. One click opens the existing slideshow without opening the pull request. This is option A, the header button, which you picked from the design page (docket-q-54eb0bb16417919b). Nothing else on the card moves.

```text
resting card with images     [View 2 screenshots]      click -> slideshow at the first image; Escape -> same place in the list
some images failed           [View 2 screenshots]  1 unavailable
all failed                   [Retry screenshot]  Image unavailable
no images                    no button
nothing is downloaded until the click; the count comes from the pull request text
Approve: unchanged (two clicks, checked against the exact version); viewing never approves or dismisses
```

The click, retry and finished states are one small table over the loader the opened pull request already uses, so the card and the reader share one cache.

## Try it

After the coordinator installs this: open **Decisions**, then **Pull requests**. A card whose pull request has before and after images shows **View N screenshots** at its top right. Click it: the slideshow opens on the first image; arrow keys move; Escape puts you back where you were, with the card not opened and nothing approved.

## Evidence

- A real pointer click in a rendered test failed first (`missing View 2 screenshots`) and passes at both widths: no request before the click, two images from a body that repeats one, first slide, Escape, the same scroll position, reopening without new requests, and no approval record written. Partial failure and retry have their own tests.
- Comparing before and after pixel by pixel, the only difference in each capture is the button itself: title, row height and Approve do not move.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the integration tip (the tip has since gained documentation only).

Made-up data, offscreen captures.

| Before | After |
| --- | --- |
| ![before narrow](https://github.com/rpmessner/docket/blob/ada5c628327152e9c819efbdd24e6568f9a1b294/docket-1ob/before-658.png?raw=true) | ![after narrow](https://github.com/rpmessner/docket/blob/ada5c628327152e9c819efbdd24e6568f9a1b294/docket-1ob/after-658.png?raw=true) button on the card that has images |
| ![before wide](https://github.com/rpmessner/docket/blob/ada5c628327152e9c819efbdd24e6568f9a1b294/docket-1ob/before-1198.png?raw=true) | ![after wide](https://github.com/rpmessner/docket/blob/ada5c628327152e9c819efbdd24e6568f9a1b294/docket-1ob/after-1198.png?raw=true) |
| new | ![states](https://github.com/rpmessner/docket/blob/ada5c628327152e9c819efbdd24e6568f9a1b294/docket-1ob/states-a.png?raw=true) the design render you picked from: none, one, ten, loading, failed, partly failed |

**Not verified:**
- Question cards with image evidence do not get the button; that belongs to the design-approval slice docket-kln.
- A reply arriving late while you switch projects was reviewed in code, not timed against a real network.
- Pull requests on far machines (read-only rows) are unchanged.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One new button on pull request cards that have images.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
