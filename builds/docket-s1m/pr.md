## Summary

One thing you need to do shows as one action. Before, when a coordinator put a ticket on hold "waiting on the owner", the hold appeared on Your steps as a second action with the coordinator's note as its instruction ("Waiting on the owner's answer", "Agent's next step: Resume test-6"), beside the real question or step for the same thing.

```text
docket hold <id> --waits-on owner --reason "..."
  the ticket already has an open question or step   ->  exit 2, names that ask: it is already accounted for
  the reason starts with waits / waiting / blocked / pending   ->  exit 2: the reason is shown to the owner as an instruction
  otherwise                                         ->  as before: one step, with the reason as the instruction

docket hold <id> --waits-on <question id | step id> --reason "<coordinator's note>"      new
  records why the ticket waits; adds no action
  the ticket reads "waiting on you" with the ask's own text, never the note
  ends by itself when the ask is answered, done, declined or withdrawn

docket hold --list --json    "ask_text" for a linked hold; "other_open_ask" marks an old owner hold that duplicates another ask
```

Existing duplicate holds are not migrated automatically; coordinators release them using the new marker.

## Try it

After the coordinator installs this and releases the old duplicate holds, Your steps should no longer list anything titled like "Waiting on the owner's answer": each row is something to do. On the Go tab, an approved ticket that waits on you shows the instruction itself with **View step**.

## Evidence

- **Before:** the hold command exited 0 with an open step on the ticket, and the window listed two actions for test-6.
  **After:** exit 2 naming the ask; with a linked hold, one action. Tested for a question and for a step, the four refused note openings, answer / Done / withdrawal ending the hold, a target in another configured repo, and a repo going offline (the window shows the ask's id, never the private note).
- Rendered tests at 658 and 1198 (`linked_trial`).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures (crop: look at the last rows of Your steps):

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/e1d15f6f5545ee30d3365ff5ca3d491e5b660db0/docket-s1m/before-steps-1198.png?raw=true) test-6 appears twice: the real step, then "Waiting on the owner's answer"; the badge says 7 | ![after](https://github.com/rpmessner/docket/blob/e1d15f6f5545ee30d3365ff5ca3d491e5b660db0/docket-s1m/after-steps-1198.png?raw=true) test-6 appears once; the badge says 6 |
| ![before](https://github.com/rpmessner/docket/blob/e1d15f6f5545ee30d3365ff5ca3d491e5b660db0/docket-s1m/before-steps-658.png?raw=true) narrow | ![after](https://github.com/rpmessner/docket/blob/e1d15f6f5545ee30d3365ff5ca3d491e5b660db0/docket-s1m/after-steps-658.png?raw=true) narrow |
| new | ![after](https://github.com/rpmessner/docket/blob/e1d15f6f5545ee30d3365ff5ca3d491e5b660db0/docket-s1m/after-go-1198.png?raw=true) Go tab, Approved: test-6 shows the instruction and View step |

**Not verified:**
- No real hold was created or released; the duplicates in the real repos are still there until coordinators release them after install.
- The refusal of note-style reasons is a check on the first word, so a note phrased another way still becomes an instruction.
- "Agent's next step: Resume ..." still appears on plain owner holds (left for docket-akf.1).

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Coordinators in every repo call `docket hold --waits-on owner`. After install, calls that used to succeed are refused when an ask already exists or the reason reads as a note. The skills coordinator has the new rules; an older skills checkout gets a clear exit 2 and message, not a silent change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
