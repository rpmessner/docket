# docket-yzw report: a mention in a pull body no longer makes a ticket in review

Branch: `fix/docket-yzw-mention-review` (worktree `~/dev/utils/docket-mentionreview`)
Passing HEAD: `cd8771b9`. Base: `453743d6`.

## Summary

A ticket counts as in review only when an open pull request names it as its work: its branch name, or the `Tickets:` line in its body. A prose mention no longer counts. Pull requests that name neither (older pulls) keep today's behaviour: mentions in the title and body.

- New `docket_core::forge::pull_tickets(branch, title, body)`. Branch and `Tickets:` line decide. If the branch names nothing and the body has no `Tickets:` line, it falls back to mentions in title and body.
- Call sites switched to it:
  - `docket-cli` `stalled` pull index. This feeds `ready --go` pickup (`in_review`) and stalled's in-review accounting.
  - `docket-window` go pickup (`ticket_reviews`).
  - `docket-window` board standalone review set.
- Unchanged, already branch-only: the coordinator wake filter (`remote/notify.rs`) and the `remote.rs` evidence (both use `head` only).
- `crates/docket-cli/tests/stalled.rs`: the fake `gh` fixture said `Fixes <ticket>.` in the body, which was the prose-mention case. It now says `Tickets: <ticket>.`, so the explicit work signal is what those tests model.

## Evidence

1. **Red first.** `forge::tests::pull_tickets_follow_branch_and_tickets_line_only` failed on a `todo!()` stub, then passed with the implementation.
2. **E2E probe, scratch repo, fake `gh`** (removed afterwards). Tickets `demo-0rm` (A) and `demo-gmm` (B), both `go --owner`, then `docket ready --go --json`:
   - PR #7, branch `feat/demo-0rm-index`, body `Tickets: demo-0rm` plus prose `Fixes demo-gmm in prose.` → `demo-0rm in_review`, `demo-gmm unclaimed`. This is the reported bug, now fixed.
   - Same PR, body `Tickets: demo-0rm demo-gmm` → `demo-gmm in_review`.
   - PR #8, branch `feat/misc`, no `Tickets:` line, body `See demo-gmm` → `demo-gmm in_review` (fallback).
3. **Unit:** `cargo test -p docket-core -p docket-cli --locked` passed (after the stalled fixture update). `cargo test -p docket-window --lib --locked`: 803 passed.
4. **Final gate**, from the main checkout under the shared lock: `check_gate docket-yzw: ok`, then `gates fix/docket-yzw-mention-review: ok` at HEAD `cd8771b9`. Logs for earlier failed attempts: `builds/docket-yzw/gate-fail-{1,2,3}.log` (fmt, clippy, and a typo in my second recording; all fixed).
5. **Listed gates recorded** with `closeout.py gate docket-yzw` (the seven AGENTS.md Rust gate commands, in order): `ok` at the same HEAD.

## Commits

- `ab28d5cc` fix(docket-yzw): read pull tickets from branch and Tickets line
- `a3a140fe` fix(docket-yzw): map pull requests to tickets with pull_tickets
- `cac381f3` fix(docket-yzw): format pull ticket mapping
- `f375cb2f` test(docket-yzw): assert empty ticket list with assert_eq
- `cd8771b9` fix(docket-yzw): satisfy clippy in pull ticket parser

## Review notes

Diff reviewed against `453743d6`. Run in this session, no subagents.

- **Standards:** clean on `cargo fmt --check` and `clippy` (workspace, all targets, deny warnings). Two clippy findings were fixed in the commits above. No `#[allow]` added.
- **Spec:** the ticket's "How to check" is covered by the probe above. Prose-only mention → not in review and in next. `Tickets:` naming B → in review.
- **Risk:**
  - Wire formats and public APIs: one new public `forge::pull_tickets` function. No JSON shape changed.
  - Persistence and concurrency: none.
  - Parsing: a `Tickets:` line inside a fenced code block or a quote would still count. Accepted: it is an explicit line, not prose.
  - Fixture change in `tests/stalled.rs` (see Summary). Those three tests encoded the prose-mention rule and now model the explicit signal.
- **Critical / Important findings:** none open.

## Remaining work and open items

- **Routing, not in review:** `coordinator/notices.rs` `Pull::ticket_hint` and `docket-window` `pulls.rs` `Pull::ticket_hint` still pick a ticket from prose mentions in title and body when the branch names none. They choose which owner gets a pull notice, not pickup or review. I left them alone because the ticket's Touches list does not name routing. Suggest a separate ticket to switch them to `pull_tickets`.
- **Window not exercised end to end:** I did not run the docket window against the probe repo. The board change is a one-line source change covered by the window lib tests.

## Try it

Not user-facing in the Design sense: no visual change, Design: None. The behaviour change is visible in `docket ready --go` and the window board when a PR mentions a ticket in prose. I did not start a preview, so there is no preview unit, owner, URL or walkthrough. Say if you want one. Nothing is left running: no scratch windows, no test terminals (this build started no `hc` sessions).
