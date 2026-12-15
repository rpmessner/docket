# docket-rex: CLI help

Default help went from 77 lines to 24 (77 columns max). The critique counted 58; that's the number of catalog paths, not the current line count. Fresh installed CLI output confirmed the parking overlap and migration notes in `go --help`. Captures below are stdout, not the owner's screen.

`docket help migration` covers copy-records, go --migrate, ready --unmarked, park-unmarked and both check repairs. Triage shows how to park one ticket. Go describes removing approval and what happens when the last approval goes away. No renames proposed.

Branch `fix/docket-rex-cli-help`: `93922a6`, `d37e73a`. Merge of `origin/feat/docket-dnc.37.3-split-desk` before the gate: already up to date. No push or PR. The pre-existing untracked `tickets/docket-rex.md` remains untouched. No scratch terminals, windows or browser preview. Coordinator owns publication and ticket closure; no implementation work left.

## Try it

```sh
/home/rpmessner/dev/utils/docket-clihelp/target/debug/docket --help
/home/rpmessner/dev/utils/docket-clihelp/target/debug/docket help migration
```

Expect six groups on the first page and six upgrade or repair commands on the second. Neither command changes data.

## Review against a2617f64d81a3049d6184ea45f22a4620e24ce97

### Standards

Fixed the Clippy assertion warning before the gate. No protected files, new dependencies or lint exceptions. No open findings.

### Spec

Fixed two presentation issues in review: the first draft took 25 rows and the README example parked the ticket immediately after approving it. Moved parking into its own example. No open findings. Window design was outside this CLI ticket.

### Risk

The parser intercepts only the exact new help pair. It still uses every original option and job. `test args::tests::catalog_routes_keep_their_jobs ... ok` covers runnable paths plus hidden variants, and all 58 paths have both help routes tested. The only intended compatibility difference is prose and layout, including usage hints. Searches of skills and dotfiles found no active caller parsing the old layout; guard tests mention cleanup and help spellings that still work. No storage, wire or concurrency changes. No open findings.

## Skills coordinator

`--skill` lines changed by this branch: **none**. `cmp` matched the built output to `src/skill.txt`, unchanged from base. The installed binary predates separate capacity wording already in the base (lines 40–43); this branch did not edit it.

## Verification

The root fixture first failed on the old list; migration first failed with unknown command. Focused CLI tests then passed (3 unit, 11 help). Final binary stdout matched both fixtures byte for byte. `git diff --check` clean. Main-checkout `docket check`: valid, no errors; unrelated claimed-without-build warnings for docket-9hn, docket-fq7 and docket-lqi.2. Worktree commit hook warned about existing Go marks on docket-e7x and docket-v4f.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output in this worktree's `target/rex-gate.log`. 38 Rust result lines total 512 passed, 0 failed, 0 ignored including the repeated boundary check. A passing scratch question test printed missing evidence and recommendation warnings. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (514 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.330s

OK
```

## Before: installed docket --help (77 lines)

```text
docket tracks tickets, dependencies and decisions in Markdown files.

Usage: docket <command> [options]

Read
  pull                 Read local approvals and requests for fixes.
  pull show            Read a watched pull request's approval.
  pull sent-back       List requests for fixes, optionally for one pull request.
  coordinator          Find the live coordinator for each configured repo.
  stalled              List Go tickets with no visible progress.
  capacity             Check build slots before dispatching go work.
  ready                Find unblocked work in priority order.
  ls                   List tickets, including closed ones.
  ages                 List ticket age and idle days, longest idle first.
  show                 Read one ticket and its notes.
  tree                 Show parent and child tickets.
  graph                Show dependencies by epic.
  check                Validate tickets and document paths.
  repo status          Check this checkout's request without changing it.

Write
  repo                 Request a place in the owner's window.
  repo request         Ask the owner to add this checkout.
  repo withdraw        Withdraw this checkout's pending request.
  init                 Create tickets/ and docket.toml.
  new                  Create a ticket.
  update               Change ticket fields or start work.
  note                 Append a dated note.
  close                Close a ticket with a reason.
  reopen               Return a ticket to open.
  build-limit          Set or clear a build limit (owner only).
  park-unmarked        Move all open tickets without Go to Backlog.
  triage               List idle tickets or record an owner decision.
  hold                 Record why approved work is waiting.
  release              Release a hold without clearing Go.
  copy-records         Copy legacy questions and steps to the shared store.
  go                   Approve or clear work (owner only).
  stage                Set or clear a ticket's stage.
  dep                  Manage blockers.
  dep add              Block one ticket on another.
  dep rm               Remove a blocker.
  step                 Track work only the owner can do.
  step create          Request an owner action.
  step list            List open owner steps.
  step show            Read an owner step.
  step withdraw        Withdraw your request.
  step done            Mark a step done.
  step cannot-do       Explain why a step cannot be done.

Documents
  doc                  Find where documents belong.
  doc path             Print a build or note path.

Questions
  question             Ask the owner for a decision.
  question new         Record a question for the owner.
  question ls          List questions and their status.
  question show        Read a question and its history.
  question answer      Respond to a question (owner only).
  question evidence    Add requested evidence and reopen.
  question withdraw    Withdraw an unresolved question.
  question reopen      Reconsider an answer (owner only).
  question wait        Wait for a response or withdrawal.

Window
  ui                   Open the ticket dashboard.
  ui install-launcher  Add Docket to the Linux app menu.
  ui state             Read the running window.
  ui shot              Save a PNG of the running window.
  ui events            Read the local window log.
  ui send              Navigate the running window.

New Git repo? Run docket init --prefix app, then docket new 'First task'.
For existing tickets, run docket ready, then docket show <id>.
Run docket help <command> or docket <command> --help for examples.
Pipes get JSON except doc path (bare path). --json forces JSON.
Use docket --version for the version. Agents: run docket --skill.
```

## After: worktree docket --help (24 lines)

```text
Usage: docket <command> [options]
Read tickets
  ready, ls, show       Find unblocked work, list tickets or read one ticket.
  ages, tree, graph     See idle time, ticket families or dependencies.
Change tickets
  new, update, note     Create a ticket, edit it or add a note.
  close, reopen         Close a ticket with a reason or reopen it.
  stage, dep, doc path  Set a stage, manage blockers or find a document path.
Questions and steps for the owner
  question, step        Ask for a decision or request an action.
Approval
  go                    Give or remove approval as the owner.
  triage                Review idle work or park a ticket in Backlog.
  pull                  Check pull request approvals and requests for fixes.
Builds and capacity
  capacity, build-limit Check available slots or set a limit as the owner.
  stalled, coordinator  Find stalled work or its coordinator.
  hold, release         Record why work is waiting or lift a hold.
Setup
  init, repo            Run docket init --prefix app or manage repo requests.
  check, ui             Validate tickets or use the Docket window.

Run docket help <command> for examples or docket help migration for repairs.
Run docket --skill for the agent guide or docket --version for the version.
```
