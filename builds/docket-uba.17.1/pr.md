## Summary

Board, List and Graph now have one header. The tabs stay put when you switch.

```text
Board | List | Graph · project · Needs you · notices        [tab tools]
  Board  epic filter stays beside the notices, as before
  List   search, Status menu, decisions toggle
  Graph  zoom, Fit, decisions toggle
```

What you will see change:

- List and Graph lose the project tab row and the boxed tabs. Projects are picked from the project button, which still shows each project's count.
- Board's order changes: tabs first, then the project button and Needs you.
- Needs you is the all-projects count on every tab. On Board it used to count only the project in view.
- List's status choices are now a **Status** menu, and the search box reads "Search".
- At 760 wide the notices shrink: "+ 1" for repo requests, "Relaunch to update", and an icon for unavailable pull details. Hover for the full text.

The Hide/Show decisions toggle stays until docket-uba.17.4 removes the panel.

Tickets: docket-uba.17.1

## Try it

From the worktree, run `mise exec -- cargo run --locked -p docket-cli -- ui`.

1. Switch between the three tabs, wide and at about 760 wide. The tabs do not move.
2. On List, press `/`, type, then Tab to Status.
3. On Graph, open an epic and use zoom and Fit.
4. Open the project button and Needs you from each tab.

## Evidence

Captures use made-up data with every notice showing. Each image is Board, List and Graph from top to bottom. Look at the top bar: before, it changes shape between tabs, and at 760 wide Board's is cut off.

| Change | Before | After |
| --- | --- | --- |
| docket-uba.17.1/shared-header (1642 wide) | ![before](https://github.com/rpmessner/docket/blob/bee38016287c59827443adb686ef7421d1efecd0/docket-uba.17.1/shared-header/build-before-wide.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bee38016287c59827443adb686ef7421d1efecd0/docket-uba.17.1/shared-header/build-after-wide.png?raw=true) |
| docket-uba.17.1/shared-header (760 wide) | ![before](https://github.com/rpmessner/docket/blob/bee38016287c59827443adb686ef7421d1efecd0/docket-uba.17.1/shared-header/build-before-narrow.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/bee38016287c59827443adb686ef7421d1efecd0/docket-uba.17.1/shared-header/build-after-narrow.png?raw=true) |

Captured: d15d5f6cb0f07419edc7bfedc75a5868b32dde1e 9b9a693695db2ac7e8b357fce3fca842f38766ee

The before images were rendered from 63dc05a33, the branch point. Main has changed no window code since.

- 40 focused window tests, docket-window Clippy, formatting and diff checks passed.
- Five answer-delivery tests failed in a broader input-test run, and fail the same way on the untouched branch point.
- Not run: the native desktop window.

## Merge Danger

**Door:** two-way

**Blast Radius:** window-wide

The top of every ticket view changes, and many interaction tests now reach projects through the picker.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
