## Summary

Tickets: docket-nwi.16
Design: None: nothing a user sees changes.

When docket grants a project a build slot, its coordinator gets one notice saying so and when to start it by.

```text
docket capacity (the only ranking read)
  rank under the machine lock → append grant lines to the wait history
  drop the lock
  for each grant line this read wrote
    send to that project's coordinator route:
      [docket] Slot granted: docket-abc, fix round. Start it by 14:32.
```

- **Once per grant:** a grant is written once under the lock, so a second reader sends nothing. A re-grant after a lapse is a new line with a new time, so it gets a new notice.
- **Job names:** build, design round, fix round, resume, step-up, build after pick, self build.
- **Parked or unreachable route:** nothing is sent and no error is raised; the grant stands.

## Evidence

- **Core:** a second read of the same grant owes no notice. A lapse pauses the project, the coordinator's read re-grants it, and exactly one new notice is owed, with the new time (`10:22`). The wording and the start-by time are checked in UTC and America/New_York.
- **CLI with a fake `hc`:** two capacity reads produce exactly one `[docket] Slot granted: apple-…, build. Start it by HH:MM.` send. With an unreachable coordinator, nothing is sent and the grant stands.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** coordinator notices

- **Reads can now send:** `docket capacity` sends a Herdr message when it writes a grant, as spec decision 22 asks.
- **No resend:** a grant made while the coordinator is unreachable, or a crash between the write and the send, means no notice. Unlike ready notices, nothing resends it later. I accepted that rather than add stored notice state. The grant still shows in `docket capacity`. An unused grant lapses after 10 minutes, and the coordinator's next read re-grants it with a fresh notice.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
