## Summary

Tickets: docket-nwi.34
Design: docket-nwi.34 docket-q-fe5dd675cfe2c5a1 e647921f20548c2be034d9c31c3d093184a2ef61488f1b67802095d8fefebe42 Ticket and project
Visual change: docket-nwi.34/board-1198-dark: a ticket whose grants ran out unused moves to the Stalled column with "Grant ran out unused · 3 times", at 1198 dark
Visual change: docket-nwi.34/stalled-list-1198-dark: the List's Stalled filter shows it with the same reason, at 1198 dark
Visual change: docket-nwi.34/capacity-1198-dark: under capacity, the project's lapse total and the launcher's refusal reason; the footer counts the stall, at 1198 dark
Visual change: docket-nwi.34/project-row-1198-dark: the project tab gains a Stalled mark, at 1198 dark
Visual change: docket-nwi.34/board-658-light: the Stalled column at 658 light
Visual change: docket-nwi.34/stalled-list-658-light: the Stalled List at 658 light
Visual change: docket-nwi.34/capacity-658-light: the capacity warning at 658 light
Visual change: docket-nwi.34/project-row-658-light: the project tab mark at 658 light

A slot grant that ran out unused, often because the launcher refused it, used to leave the ticket looking like it was just waiting. Now it shows as a stall, with the reason.

```diff
 journal: Lapsed lines since the project's last build start   # seeing the queue or a turn doesn't reset it
+  ticket   -> Stalled on Board and List: "Grant ran out unused · N times"
+  project  -> tab mark; under capacity: "<Project> · N grants ran out unused"
+             + "Launcher refused: <reason>" when the launcher recorded one
 docket slot launch-failed TICKET LAUNCH_ID
+  [--reason TEXT]   # stored only when docket accepts the failure; calls without it still work
 docket stalled --json
+  stalled.project_grant_lapses {count, launch_failure_reason}
+  stalled.tickets[].grant_lapses {count, launch_failure_reason}
```

Slot release, requeue, pause and ranking are unchanged. The new JSON fields are optional; docket-nwi.47 adds them to the consumer contract, and the skills-side caller passes `--reason` separately.

## Try it

After installing, a ticket whose slot grant runs out three times without a launch moves to Stalled on the Board, and the project tab shows the pause mark. The capacity footer names the count and, if the launcher refused, why. `docket stalled --json` shows the same counts.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 0836db159140df123a096d70c60f89d0afcfa77d

Captured in a private headless Sway with made-up Harbor (stalled) and Kiln (building) projects, both revisions at the same data. Kiln's footer is pixel-identical at both widths.

- **Before:** `docket stalled --json` said `waiting_for_slot` for `harbor-01`, and the window showed nothing wrong.
- **After:**
  - `docket stalled --json` returns `stalled`, `Grant ran out unused · 3 times`, ticket and project counts of 3, and the refusal `expected an unclaimed ticket.`. `slot_waits` still names the job.
  - Tests that failed first and pass now:
    - core `grants_that_lapsed_since_each_projects_last_start` (saw 0, not 3);
    - the CLI `grant_lapse_*` cases (`waiting_for_slot` and `unknown option --reason`);
    - window `grant_lapses_share_the_board_list_and_footer_stall`.
  - 69 slot tests, including the retired-claim tests from main, and 7 `stalled_display` tests pass. The collision check and the gate pass at the head.
- **Extra:** the dark footer chip before and after.
- **Not verified:** a macOS window; the skills-side launcher passing `--reason`.

## Merge Danger

**Door:** two-way

**Blast Radius:** stall-display

Lapse counts don't take part in ranking. A wrong count would only mislabel a ticket as Stalled.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
