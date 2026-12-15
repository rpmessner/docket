## Summary

A project button now shows one number meaning "needs you", with the breakdown one click away, and each status colour means one thing. From the outside design critique (point 6), re-checked against fresh captures first.

This branch is built on the park-project branch (pull request 145) because both change the project buttons. **Approve 145 first**; until it merges, the diff here also shows its changes.

```diff
 project button
-  alpha (1)(1)(1)(1)        four unlabelled coloured dots
+  alpha (4)                 one neutral number; hover shows the exact count; hidden at 0; "9+" above nine
   click the number          opens Decisions for that project (pull requests first, then questions, steps, Go)
   click the name            switches project, as before

 Decisions sub-tabs
-  Questions (1)  Your steps (1)  Pull requests (1)  >(1)      coloured dots; Go hidden behind a chevron when wide
+  Questions 1    Your steps 1    Pull requests 1    Go 1    Answered

 the number = waiting questions + your open steps + pull requests awaiting you + Go items needing a decision
 parked projects show no number; watched projects count pull requests only
```

Colours, now written as a table in the spec:

| Colour | Means | No longer used for |
| --- | --- | --- |
| Red / pink | Blocked | Backlog, errors on pull requests |
| Green | Ready | Go, recommendations, "approved" |
| Yellow | Building | pull request warnings, idle, stalled, the build limit notice |
| Closed tone | Done | |

Everything that lost a colour says its state in words instead (for example "failing", "conflicts", "sent back" on a pull request).

## Try it

After the coordinator installs this: each project button shows one number. Click the number (not the name): the Decisions side opens for that project, and the four sub-tab counts add up to it.

## Evidence

- Rendered tests failed first (no total on the button; status colours still painted on the narrow pull screen; the total repeated on the picker) and pass now. Also covered: parked and watched projects, far machines, narrow and wide tabs, two-click approval still works.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip (run by the build; nothing has merged since).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before wide](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/before-1198-dark.png?raw=true) four dots per project; Go behind a chevron | ![after wide](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/after-1198-dark.png?raw=true) one number; all four sub-tabs fit |
| ![before narrow](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/before-658-dark.png?raw=true) | ![after narrow](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/after-658-dark.png?raw=true) |
| ![before light](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/before-658-light.png?raw=true) | ![after light](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/after-658-light.png?raw=true) |
| new | ![after details](https://github.com/rpmessner/docket/blob/d6c3582/docket-av0/after-658-dark-details.png?raw=true) after clicking the number |

**Not verified:**
- This removes colour from many warnings and errors, not only the badges (pull request failing / conflicts / sent back, action errors, the "Set build limit" notice, the green "Recommendation" line). It follows the one-meaning-per-colour decision, but errors are now marked by words alone. If you want one colour kept for "something is wrong", say so on this pull request.
- Pull request 154 (quieter secondary text) changes the theme tones; the two have not been looked at together.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every screen with a count, warning or error changes appearance.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
