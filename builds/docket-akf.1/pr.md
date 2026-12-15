## Summary

The wording pass: the window uses the vocabulary table you adopted (docket-q-bba6aa1ecc7e89fb), plus four layout changes you have **not** seen before. Look at the captures before approving; every visible change is listed here. No colours change in this pull request.

```diff
 words (window only; the docket go command, CLI output and JSON are unchanged)
-  tab "Go"                                  +  tab "Work approvals"
-  Mark go / Keep in Backlog                 +  Approve / Keep in Backlog           (new tickets)
-  Mark go / Bring back ...                  +  Approve / Move to Backlog           (older rows: "Awaiting approval", "Blocked, awaiting approval")
-  Mark all go                               +  Approve all ready
-  Go / Go via <epic>                        +  Approved / Approved via <epic>, with "Withdraw approval" and "Approve separately"
-  Graph: Mark N go                          +  Approve N, receipt "Approved N"
   "No epic" now only means a ticket with no epic; the project picker keeps "Bring back" for repos

 layout (not shown to you before)
1  Work approvals rows: buttons sit under the text on every row; "Approve all ready" sits directly above the rows it applies to
2  Board: a ticket whose build turn ended stays in Building, marked "turn ended · awaiting coordinator"; Builds still counts only live turns
3  Your steps and the ticket reader: the generated line "Agent's next step: Resume <same ticket>" is gone; real follow-ups stay
4  Board tiles: empty lane grids and contradictory Done counts are dropped; tickets without an epic sit under "Outside epics" and are not counted as finished epics
```

README and spec updated (the four questions the window answers, the action names, Building versus live turns). This closes the epic docket-akf.

## Try it

After the coordinator installs this: open **Decisions** and the tab that was **Go** is **Work approvals**; on a narrow window it can sit behind the arrow at the end of the tab row. Approve a ticket there: the button reads **Approve**, the row moves to **Approved** with **Withdraw approval**. On the **Board**, a stopped build's card stays in Building with the "turn ended" line.

## Evidence

- Rendered tests failed first for the old layout, lane, steps line, grouping and tab name, and pass now; batch approve, undo, inheritance, capacity and the owner-trial flow still pass.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip.

Made-up data, offscreen captures.

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/before-watch-go-658.png?raw=true) Go tab | ![after](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/after-watch-go-658.png?raw=true) Work approvals: new labels, buttons under the text |
| ![before](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/before-watch-go-1198.png?raw=true) wide | ![after](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/after-watch-go-1198.png?raw=true) wide |
| ![before](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/before-watch-board-658.png?raw=true) ended turn | ![after](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/after-watch-board-658.png?raw=true) stays in Building, "turn ended" |
| ![before](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/before-658-mixed-board.png?raw=true) Board tiles | ![after](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/after-658-mixed-board.png?raw=true) no empty grids; Outside epics |
| ![before](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/before-steps-final-list-658.png?raw=true) steps | ![after](https://github.com/rpmessner/docket/blob/81aee9591d4a2b11eb417d656045bb93ad8b2e10/docket-akf.1/after-steps-final-list-658.png?raw=true) no "Resume" boilerplate |

**Not verified:**
- The "before" captures predate the colour changes you objected to; the "after" ones include them because this branch sits on the current build. That difference is not from this pull request and is being restored separately (docket-jei).
- The longer tab name can be hidden behind the arrow at about 1200 wide.
- Agents and the CLI still say "go"; only the window changed, as the table specified.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every label on the approvals tab changes; muscle memory for "Mark go" goes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
