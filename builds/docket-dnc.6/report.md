# docket-dnc.6 — questions on the command line

Ready for coordinator integration. Branch `feat/docket-dnc.6-questions-cli`, clean after commit. No push, PR, ticket edits or live repo question writes.

## Changes

`docket question new|ls|show|answer|withdraw|evidence|reopen|wait`, one module per verb. Requires a cut-over main checkout (`docket.toml`). Files are `questions/<prefix>-q-<16 hex digits>.md`: typed JSON frontmatter between `---` lines, verbatim Markdown ask, then Evidence and History sections with one JSON value per bullet. Reads replay the history through `docket_fsm` and reject inconsistent status or approvals. Writes reuse the ticket lock, temp file, sync, recheck and atomic publication. No new dependencies.

Window seam: `docket_core::question::Questions::open(cwd)`, `list`, `show`, `change(id, Action::Accept, true)` (or another action). A successful `Change` contains the saved `question` and optional `notification` for `question.header.asked_by`. The caller delivers it after publication. `Question::approves(pr_url)` checks the exact evidence, current answered confirm and explicit acceptance. In show JSON these are `evidence`, `status: "answered"`, `kind: "confirm"`, `answer: "accept"`; written text is `{"write":"..."}` and cannot approve. `--ryan` is explicit intent, not identity authentication.

## Acceptance evidence

- Seven core tests in `crates/docket-core/src/question/tests.rs` cover the six rules and exact 11 allowed edges, checking the generated table against `step`. CLI tests in `crates/docket-cli/tests/questions.rs` cover history retention, Ryan-only answers, publication before send, exact PR approval, reopen notification and final withdrawal. A fake hc snapshots the file at send time and fails delivery; the saved record remains readable.
- `waits_through_open_and_set_aside_then_prints_other_process_answer`: separate CLI processes, exit 0 and JSON answer `ship it`. Independent pseudo-terminal check in a fresh Git fixture printed `answered` then `Ship today` and exited 0. Forced `show --json` on a terminal also parsed correctly. Needs-evidence and withdrawn return immediately.
- Timeout is whole seconds, exit 124 (ordinary errors 2). Both open and set-aside timed out with `--timeout 0`. The waiter reopens just the named file once per second, sleeping up to the remaining timeout. This follows inode replacement without a watcher dependency or repeated Git/Herdr calls. It observes current state, not transient states between samples.
- `worktree_uses_main_and_warns_on_missing_context` creates a real linked fixture worktree, checks the main-only file and round-trips it through show/ls; checks both warnings on stderr.

## Standards

Minor, fixed: terminal history used Debug values (`question.rs`, history loop); now labels written and picked answers. Preserved the original read-only ticket diagnostic in `repository/write.rs`. The core question model contains no transport or terminal IO. Existing graph hc query helper moved to `docket-core/src/herdr.rs` for reuse; `graph::live_tickets` remains available. No lint exceptions. No open findings.

## Spec

Important, fixed: `question/new.rs` rejected asks beginning with `---`. Reproduced and covered by `validates_picks_and_preserves_markdown`, including single and multiple picks. No open ticket gaps. Declined to judge the global merge hook and window interaction: separate cutover/window builds, not part of this branch.

## Risk

Important, fixed: unbounded hc lookups could stall creation. The slow-client test failed before the fix and passes with bounded lookup (500 ms) and send (5 s). Failed sends warn; no rollback. No live agent delivery attempted; only a real `hc get` shape probe and fake client delivery tests. A timeout cannot prove non-delivery; check the record before retrying.

Proof at CLI level: `competing_answers_publish_once ... ok`, `inconsistent_approval_fails_closed ... ok`, `sends_only_after_publication_and_notifies_on_reopen ... ok`. Only one writer wins and the history matches its answer. A manual reopening appended without updating approval metadata makes show, wait and mutation fail closed. All 12 existing ticket-write tests passed. The lock coordinates participating writers, not arbitrary external editors. Cheapest recheck: `/usr/sbin/mise exec -- cargo test --locked -p docket-cli --test questions`.

## Try it

Terminal A (Bash, from this build machine):

```bash
D=/home/rpmessner/dev/utils/docket-questions/target/debug/docket
scratch=$(mktemp -d) && cd "$scratch" || exit 1
git init -q
mkdir tickets
printf "prefix = 'demo'\n" > docket.toml
id() { python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])'; }
ticket=$("$D" new Demo | id)
q=$(env -u HC_TERMINAL_ID "$D" question new --ticket "$ticket" --kind text --title Release --ask 'Ship today?' --recommendation Yes --evidence "$ticket" | id)
printf 'Terminal B: cd %q && %q question answer %q --ryan "Ship today"\n' "$scratch" "$D" "$q"
"$D" question wait "$q"
echo "exit $?"
```

Terminal B: paste the exact `cd ... && ...` command printed after `Terminal B:`. It shows the answered question. Within about a second A prints `answered`, `Ship today`, `exit 0` on separate lines. The demo omits Herdr addressing to avoid sending to a live terminal.

## Commits

- `f5fbea4f13a70fe050e206ce6627d388bfec4c75` lifecycle and tests
- `4662b6f83e97d92ac95105d8110efa1ced14654f` storage and publication
- `b05da42b98665547c82cf1d60bccc8cd521262d0` CLI and process tests
- `185b575a4642dd6ec6a6f9656cd93fef76a63cd2` review fixes and regression tests

Reviewed against `6402d759c64930f4f790bf96d6486e0799f00a5f`; `git diff --check` clean. Hooks passed. Remaining work: coordinator integration and later live window/Herdr check.

## Final gate

`scripts/gate.sh` exit 0 after review fixes. Format and warnings-denied Clippy passed, 56 Rust unit/integration tests and 2 compile-fail doctests passed, none failed. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (56 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.240s

OK
```
