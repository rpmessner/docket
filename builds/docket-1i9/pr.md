## Summary

Tickets: docket-1i9
Design: None: nothing a user sees changes.

Unparking a project now wakes its coordinator, so it checks for stalled work instead of staying idle until something else wakes it. This is the docket half of docket-8o4; the skills half (sk-nz8) handles the notice.

```text
parking::change -> Change { config, main, unparked }
  unparked = true only on Parked + BringBack -> Active
window park_project / docket unpark --owner
  if unparked: Wake::Unparked(project).attempt(route)     best effort, never fails the unpark
    -> "[docket] unparked: <project>"                     (+ the global coordinator suffix when covered)
```

- Already active, repeated unpark, or a parked route: nothing sent.
- Herdr missing or `hc send` failing: the unpark still succeeds and nothing is sent.
- Not replayed later: a missed unpark notice leaves today's behaviour.

## Evidence

- Red then green at each seam: `parking::change` (unparked only on Parked to Active), `Wake::Unparked` formatting and validation, `docket unpark --owner` against a fake Herdr (4 tests: repo coordinator, from a linked worktree, already active, Herdr unavailable), and the window's park toggle (sends once, skips an already active project, sends nothing without Herdr).
- Full gate recorded with closeout at fbd71f5e (6m35s).

## Merge Danger

**Door:** two-way

**Blast Radius:** notices

One extra best-effort notice on unpark. If it misfires, the coordinator gets a spurious wake and finds nothing to do.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
