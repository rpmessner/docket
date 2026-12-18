## Summary

Tickets: docket-e65
Design: None: nothing a user sees changes.

Docket's half of keeping approved work moving without the owner asking. It covers three ways work stalled on another machine: a usage limit, a hold whose cause had cleared, and a sent-back pull request that nobody worked.

```text
docket hold ID --reason R --waits-on condition:<auth|quota|harness> --recheck CMD | --reset-at TIME
  owner: coordinator, pickup: held           never waiting_on_you, never expires like a rescope
  reset_at passed -> clearable: true         in hold --list, ready --go and stalled (board "work")
  docket never runs CMD itself; a coordinator or skill does, then releases

send back (window)
  wake "[docket pull] sent back ..." to the coordinator; queued and replayed if it can't be reached
  retire holds waiting on that pull request
  the pull request at that head no longer counts as in review; a new push restores it

docket stalled
  a build terminal whose final screen shows an agy, pi or codex usage limit
    -> needs_attention { kind: usage_limit, harness, detail, reset_at? }
```

- Hold kinds and who owns them are one table (`pickup/kind.rs`, `docket_fsm::machine!`).
- Existing hold files and every pickup value are unchanged, so go-state reads them as before.
- The skills half reads these fields: sk-z5v (rechecks and reset times), sk-vat (usage-limit stops) and sk-flt (harness holds on affected tickets only).

## Evidence

- Red then green for each part:
  - A condition hold belongs to the coordinator and is clearable after its reset time.
  - A send-back wakes the coordinator, retires the pull request hold and leaves in review (CLI, and 11 window send-back tests).
  - Usage-limit stops are detected for agy, pi and codex; unknown screens and quoted examples stay as today.
- Usage-limit reads are bounded (approved or tracked tickets only, a 3 s deadline).
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** holds, stalled, send-back

New hold fields are optional and existing files read unchanged. The risk is a false usage-limit flag from screen text; unknown text is ignored.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
