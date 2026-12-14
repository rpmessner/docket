## Summary

A ticket whose Go comes from its epic no longer offers a bare **Mark go**, and every view says where the Go comes from.

```text
one function, go::wording(direct mark, granting epic) -> label + action, used by every view

  direct Go     "Go"            + Remove go
  inherited Go  "Go via <epic>" + Keep Go if the epic loses it   (secondary, beside the status)
  no Go         no badge        + Mark go
```

| View | Direct | Inherited | No Go |
| --- | --- | --- | --- |
| Detail | Go · clear → Go + Remove go | Go via E + **Mark go** → Go via E + Keep Go if the epic loses it | Mark go, unchanged |
| Board card, Graph node, Timeline row | Go, unchanged | Go → Go via E | none |
| List row | none → Go | none → Go via E | none |
| Go tab | adds Go | adds Go via E | Mark go + Backlog, unchanged |

The secondary action stays because a direct mark does something real: it survives the epic losing its mark. What the marks mean, the core and who may set them are unchanged.

## Try it

After the coordinator installs this and restarts the window: open **Graph** and click docket-dnc.37.26 (Go through its epic). The node reads **Go via docket-dnc.37**; the detail view shows the same words with **Keep Go if the epic loses it** beside them, and no Mark go button by the title. A ticket you marked directly shows **Go** and **Remove go**.

## Evidence

- **Before:** the detail view chose its button from the ticket's own mark while other views showed the effective approval; the new rendered test failed on the old Graph label.
  **After:** the test passes for all three states on the Graph and in the detail view at 658 and 1198, clicks the secondary action, clears the epic's mark in the fixture and confirms the ticket keeps its own Go; removing it restores the inherited wording.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.

Made-up data, offscreen captures of a ticket with inherited Go:

| Before | After |
| --- | --- |
| ![before 1198](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.27/before-inherited-1198.png?raw=true) Node says Go, detail offers Mark go | ![after 1198](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.27/after-inherited-1198.png?raw=true) Both say Go via test-1; the action says what it does |
| ![before 658](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.27/before-inherited-658.png?raw=true) Narrow | ![after 658](https://github.com/rpmessner/docket/blob/90cd544c28294b3339f86b7e479363c95195e792/docket-dnc.37.27/after-inherited-658.png?raw=true) Narrow |

**Not verified:** the installed window on the owner's desktop. Very long epic IDs can truncate on compact cards; the detail view shows them in full.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Labels and which button is offered, in five views. The List gains a Go label it did not have.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
