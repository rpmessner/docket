# Fix round 1: docket-dnc.20 — what the log missed in Ryan's first real session

Standing rules from /home/rpmessner/dev/utils/docket/builds/docket-dnc.20/brief.md apply unchanged, except: PR #29 is merged, so work on a new branch. In your worktree run `git fetch origin && git switch --no-track -c feat/docket-dnc.20-log-fixes origin/main`. Report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.20/report-2.md and send `[docket-dnc.20 report] <that path>` to t1.

The coordinator read back a 30-second session of Ryan's from events.jsonl (pid 1378431, 2026-12-13). Findings:

1. **Board card clicks do not say which card.** A click on a board card logs `{"kind":"click","hit":"Pick"}` with no ticket id, and no navigation record follows, although the window went to Reading with a selection. Same for the repo buttons (`hit":"Switch"`, the repo is only inferable from the next record's `repo`), Board/Graph/Questions buttons and Close: a click record but no navigation record. In the graph, a card click logs both. Required: every transition taken by a pointer click produces a navigation record (state, event, next, target) exactly as `send` does, and the click record's `hit` names the thing hit (ticket id, repo name, or control name), not the event name. One path for both sources.
2. **Per-move noise.** Every pointer move during a pan logs a `gesture` Drag record (99 gesture records in 30 s), and every wheel tick logs a scroll record (57). The ticket says summarised. Required: a pan is Press, then one drag_end carrying the total movement and resulting pan; a scroll burst (ticks closer than a stated gap, say 150 ms) is one record with the total delta and final position. Press/Release pairs that end in a click need not be logged separately from the click.
3. **drag_end has no pan value** in the records read (`pan` missing or null). It must carry the resulting pan.
4. **Zoom by wheel on the graph**: no zoom record appeared in the session; Ryan may not have zoomed. Prove with a test that a wheel zoom on the graph through real GPUI dispatch logs one zoom record per burst.
5. `docket ui events` gains `--summary`: one plain line per meaningful action, in order (time, what, target), so an agent can narrate a session without jq. Add to help and `--skill`.

Tests first for 1 to 4 through GPUI mouse dispatch in the headless window, as you did for the miss test. Gate must pass. Keep view changes small: the drawer build follows.
