## Summary

Closes the Navigation and views epic (docket-dnc.37): all 28 of its tickets are merged. The owner chose to close it (docket-q-a96c19c06d3d98e0). Per the house rule for an epic close, the README is brought up to date for a reader.

```diff
 README.md, "What the window shows"
- All projects: only Questions and Pull requests span projects; the ticket pane keeps the last project
+ All projects: both panes span projects; ticket views are grouped by project, Graph shows each project's epics
+ Back and Forward (mouse buttons, Alt+Left, Alt+Right) move through visited places like a browser

 tickets/docket-dnc.37.md
- status: open
+ status: closed, with the reason
```

## Evidence

- The two README paragraphs describe behaviour merged in pull requests 121 (history) and 123 (All projects); the old text contradicted 123.
- Gate: `scripts/gate.sh` exits 0 on this branch, including the test that reads every ticket file.
- Nothing to try: a README paragraph and a ticket file.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Documentation and a ticket file.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
