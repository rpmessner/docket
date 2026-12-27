# docket-q9m.1 round 2 report

Head `3cf9222dcb86fe884efc5b7c0dec792ab711bb51` (round 1: `b0c3c21c`, `ba0fe713`). Nothing pushed.

## What changed

- New opt-in flag `--one-ask` on `docket question new` and `docket step create`. Without it, behaviour is unchanged.
- With it, a *different* open step or question on the ticket is refused with ask.py's text on stderr and exit code 2:
  `refused: <ticket> already has open <step|question> <id>; withdraw it with `docket <kind> withdraw <id>`, then file one ask that covers both`
  (an open step is checked before an open question, as ask.py does). The same ask is still reused.
- With it, and no open record and no hold on the ticket, docket looks for the ticket's open pull request. Found: nothing is filed, the pull URL is the ask (exit 0; JSON `{id, pull, reused:true}`). Read failed: `refused: Pull request read skipped.`, exit 1. No github remote: ignored, files normally.
- Contract: `docket contract --json` `launcher_fields` lists `"question new flags": ["--one-ask"]` and `"step create flags": ["--one-ask"]`.
- Code: `ask::Scope` (`Many` | `One(lookup)`), `ask::Reuse {ticket, scope}`, `Decision/Outcome::{Conflict, Refused}`; `CliError::Refused {message, code}` prints without an `error:` prefix; `stalled::open_review` is the lookup.

## Where the pull request comes from

ask.py runs `docket stalled --json` and checks `accounted.kind == 'in_review'`. docket reads the same source `docket stalled` uses: the forge listing `pull_index` (`gh pr list`), matching the ticket by `feat/<ticket>-…` branch or a `Tickets: <id>.` body line. It does not replicate stalled's Building/GateStalled precedence.

## Deviations from the brief / ask.py (decide if wrong)

1. The brief says refuse for an open pull request; ask.py *reuses* it (exit 0, "open pull request is the ask"). I followed ask.py.
2. An owner-hold step is not counted as a conflict; the hold is released as in round 1 (ask.py's CLI would count it).
3. `--one-ask` with a design `--supersedes` successor conflicts with the old open question.
4. The pull request read (12s timeout) runs under the checkout write lock (20s lock wait): a Risk, bounded.

## Evidence

- Tests (`crates/docket-cli/tests/steps.rs`):
  - `one_ask_refuses_a_different_open_ask_and_reuses_the_same_one` (step open: different step and a question refused, exit 2, exact stderr; same reused; other ticket free; without flag files alongside)
  - `one_ask_refuses_a_different_open_question_and_reuses_the_same_one`
  - `one_ask_treats_an_open_pull_request_as_the_ask`
  - `one_ask_is_refused_when_the_pull_request_read_fails`
- Core unit tests in `ask.rs`: `one_ask_refuses_a_different_open_step_and_still_reuses_the_same`, `one_ask_treats_an_open_pull_request_as_the_ask`, `one_ask_files_when_no_pull_request_is_open`, `one_ask_is_refused_when_the_pull_request_read_was_skipped`, `one_ask_skips_the_pull_request_read_under_a_hold`.
- Contract test `contract_lists_the_ask_filing_verbs_and_the_reused_field` asserts both flags.
- `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test -p docket-core -p docket-cli --no-fail-fast` exit 0, no failures.

## Review (in-session)

- Standards: fixed clippy `too_many_arguments` (grouped into `Reuse`) and `too_many_lines` (extracted `steps::file`), typed test structs instead of `serde_json::Value`. Open: none.
- Spec: both gaps closed; deviations above. Open: none besides the deviations.
- Risk: wire format additive only (`launcher_fields`, `reused` only when true); fixture test passes. Lock held across the forge read (deviation 4). Open: accepted.

## Final gate

Command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` via `closeout.py gate docket-q9m.1`. Output: `gates feat/docket-q9m.1-ask-reuse: ok`, exit 0, at HEAD `3cf9222dcb86fe884efc5b7c0dec792ab711bb51`.

## Remaining work

None known. Test terminals: gate terminal `t89t` (ended); no scratch sessions left.
