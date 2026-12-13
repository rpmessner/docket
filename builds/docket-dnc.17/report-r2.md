# docket-dnc.17 round 2: dashboard integration

Merged `origin/main` (`9626616e61aa0cad385839ae102cea8bca546b45`) into `245017e162787b19b04ed792fa1083ec80c179e6` as `f0f2e423cd7088c9f8b54b8367216ac7400b9c02`. Resolved main.rs with the catalogue parser and main's `ui::run(json)`. Updated the existing Window entry with the real config path. No push. Clean worktree.

`scripts/gate.sh` passed (exit 0), as did the separate `cargo test -p docket-cli --locked` run (45 passed), `docket check` and the commit hook. Both walking tests cover `ui`; `ui --help` printed help and exited without opening a window. A new test verifies explicit `ui --json` reaches the launcher's refusal. With temporary config and piped stdout, `target/debug/docket ui` opened a mapped window titled `docket`, confirmed by Hyprland for test PID 1087350. I stopped that test process.

## `docket help` (68 columns maximum)

```text
docket tracks tickets, dependencies and decisions in Markdown files.

Usage: docket <command> [options]

Read
  ready                Find unblocked work in priority order.
  ls                   List tickets, including closed ones.
  show                 Read one ticket and its notes.
  tree                 Show parent and child tickets.
  graph                Show dependencies by epic.
  check                Validate tickets and document paths.

Write
  new                  Create a ticket.
  update               Change ticket fields or start work.
  note                 Append a dated note.
  close                Close a ticket with a reason.
  reopen               Return a ticket to open.
  stage                Set or clear a ticket's stage.
  dep                  Manage blockers.
  dep add              Block one ticket on another.
  dep rm               Remove a blocker.

Documents
  doc                  Find where documents belong.
  doc path             Print a build or note path.

Questions
  question             Ask Ryan for a decision.
  question new         Record a question for Ryan.
  question ls          List questions and their status.
  question show        Read a question and its history.
  question answer      Respond to a question (Ryan only).
  question evidence    Add requested evidence and reopen.
  question withdraw    Withdraw an unresolved question.
  question reopen      Reconsider an answer (Ryan only).
  question wait        Wait for a response or withdrawal.

Window
  ui                   Open the ticket dashboard.

Start with docket ready, then docket show <id>.
Run docket help <command> or docket <command> --help for examples.
Pipes get JSON except doc path (bare path). --json forces JSON.
Use docket --version for the version. Agents: run docket --skill.
```
