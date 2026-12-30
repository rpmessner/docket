## Summary

Every ticket now has one saved column (Backlog, Ready, In progress, Review, Blocked or Done), read through `Ticket::column()` and shown in `docket ticket-state --json`. A new read-only command, `docket column preview`, proposes a column for every existing ticket from today's status, Go, pauses and holds. It lists the uncertain ones for the owner.

```text
tickets/<id>.column.json      # latest move: column, cause, actor role, time, optional public reason
  no file                     → Backlog
Ticket::column()              # the one saved answer every reader uses
Ticket::column_move()         # records a move with its receipt
column::permits_actor()       # one rule: only the owner moves Backlog → Ready (for now)
docket column preview --json  # proposes, never saves or authorizes
```

Separate tickets merge on their own in Git. Two concurrent edits to the same ticket's one-line file conflict instead of mixing two moves. No private hold, pause, ask or approval details go into Git. `docket ready`, `show` and `ls` JSON are unchanged, because the released launcher pins those fields. The board, build starts and close-out are later tickets (docket-uba.2 to docket-uba.5).

Tickets: docket-uba.1

## Try it

From this branch, run `cargo build --locked -p docket-cli --no-default-features`, then run `target/debug/docket column preview --json` in the docket checkout. Every ticket gets one proposed column. On 761 tickets, five need review: docket-b0g, docket-e2w and docket-wt0 because their pull requests still need something, and docket-nwi.70 and docket-nwi.71 because their claims are unconfirmed.

## Evidence

No visible change: no pictures.

- 38 focused tests pass: column, codec, help and ticket-state.
- Workspace tests: one failure, `owner_unfixable_picture_offers_send_back`, which fails the same way on main when the data folder is empty.
- Clippy shows only main's eight known Rust 1.101 findings, which docket-cc1 fixes. The later gate steps pass: no-desktop build, cargo-deny, lint floor, text guard and Python suites. `docket check` passes.

## Merge Danger

**Door:** two-way while nothing writes column files. Once moves are saved, the files are records in `tickets/`.

**Blast Radius:** small for now. Nothing on screen reads the column yet. Readers that ignore the new files are unaffected.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
