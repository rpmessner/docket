## Summary

Tickets: docket-xg4.29
Design: docket-xg4.29 docket-q-ba6132e0ed038bd0 8d4285ce6cd6363d2e50a1fbac9bba42443df7c07776a788017e4ad36b04c276 Capacity together
Visual change: docket-xg4.29/all-projects-1198-dark: the All projects footer reads "Global coordinator · Live", "7 running in all projects", "Limit for all projects: 10" and "docket: 2 of 3"; "2 stalled" is a button.
Visual change: docket-xg4.29/all-projects-658-light: the same footer at 658, with shortened labels ("7 running", "Limit: 10") and "Start global coordinator".
Visual change: docket-xg4.29/epic-1198-dark: an epic's footer names "Start epic coordinator" and shows the repo share separately.
Visual change: docket-xg4.29/epic-658-light: the epic footer at 658, with the epic's name whole and capacity kept together.
Visual change: docket-xg4.29/global-tip-1198-dark: the global coordinator's terminal address shows only in its tip.
Visual change: docket-xg4.29/limit-tip-658-light: at 658 the shortened limit label says its scope in the tip.
Visual change: docket-xg4.29/list-stalled-1198-dark: pressing "2 stalled" opens the List with only Stalled selected.
Visual change: docket-xg4.29/repo-1198-dark: a repo footer with the scoped numbers and "Start coordinator".
Visual change: docket-xg4.29/repo-658-light: the repo footer at 658.

The footer mixed numbers for all projects with a repo's own coordinator and had a bare "Start". Every number now says what it counts and every action says what it does, as in the approved spec, which lands with this change as `docs/specs/footer-scope.md`.

```diff
 footer
-  Global coordinator: t1dx   [Focus]   2 stalled        7 running · repo 2/3   [Builds: 10]
+  Global coordinator · Live  [Focus]  [⏸ 2 stalled]     7 running in all projects  [Limit for all projects: 10]  docket: 2 of 3
-  [Start]
+  [Start coordinator] / [Start epic coordinator] / [Start global coordinator]
+  [N stalled]  ->  List, filtered to Stalled, in the repo the chip counts
```

Two changes are outside the approved pictures:

- In All projects, a repo's stalled button opens that repo's List, since that is what it counted; its tip says so ("Show stalled tickets in docket").
- Work approvals' help sentence named the old label; it now reads "Choose Set limit for all projects below to let approved work start."

**Known gap, not fixed here:** the chip's number and the Stalled filter use two different rules today, so they can disagree. An approved ticket nobody has claimed can count in the chip and show as Ready in the List; a build whose gate stalled can count and show as Building. Neither rule changed in this pull request. docket-xg4.44 (picked: "Coordinator handoff shelf") replaces both with one rule and is the next build. The pictures here use a fixture where the two agree: two claimed tickets whose agents ended.

## Try it

After this is installed, look at the bottom of the window in a repo, an epic and All projects: the running count and the limit say "all projects", the repo's share stands alone, and no Start button is bare. Press "N stalled": the List opens with only Stalled selected. Hover "Global coordinator · Live" for the terminal address. Narrow the window to about 660 px: the labels shorten and nothing is cut off.

## Evidence

Native captures in a private headless Sway, made-up data, 1198 dark and 658 light, cropped to the footer, its tips and the List. The right-hand panel is not in frame.

Captured: 9b282791b7023b552c8f97e1cf6f16126d608207 44e508bc0e05e0206512c3d81be49e348037cfb5

- **Before:** new window tests fail on the base: missing global, capacity and epic labels; the stalled click leaves Timeline open; "No global coordi…" clips at 658.
  **After:** footer, navigation and Resume tests: 45 passed. They cover the text at both widths, the address only in the tip, the stalled button from a repo and from All projects, and that the stopped and resume-failed coordinator states from #495 still fit at 658.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at 44e508bc.

Differs from the approved pictures: at 658 the padding and gaps are a few pixels tighter (panel padding 7 to 4 px, gaps 4 to 3 px, button padding 7 or 5 to 4 px) so that "No global coordinator" and the epic's name render whole, as the pictures show them.

Not verified: macOS, assistive technology.

## Merge Danger

**Door:** two-way

Revert the commits and the old labels return; nothing is stored.

**Blast Radius:** footer

Labels and spacing in the footer at every width, one new navigation (the stalled button), and one help sentence in Work approvals. How capacity, limits, coordinator state and stalled are computed is unchanged. The Builds button cut-off under about 693 px (docket-xg4.42) and the coordinator button's two meanings (docket-mrx) are separate tickets and not addressed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
