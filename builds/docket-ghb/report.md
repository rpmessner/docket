# docket-ghb — Owner steps

**Recommendation: Your steps, a separate Decisions tab.** Alpha has five steps, one question, one pull and three Go candidates. All four numbers lead to exactly what they count. The extra tab fits even in the right pane at 1198. No layout chosen or question filed. The switch defaults off.

## Compare the renders

Headless GPUI, two scratch repos, eight requests (five in alpha, three in beta), with and without tickets and copy text. Each link is relative to `/home/rpmessner/dev/utils/docket/builds/docket-ghb/`.

| DOCKET_STEPS | 658 | 1198 | Repo button and Decisions |
|---|---|---|---|
| `tab` | [narrow](steps-tab-658.png) | [split](steps-tab-1198.png) | Separate pink 5 and 3 on the repo buttons. The pink number opens Your steps. Questions stays 1 in alpha. |
| `section` | [narrow](steps-section-658.png) | [split](steps-section-1198.png) | Questions counts both (6 and 3). The list separates Your steps · 5 from Questions · 1. |
| `inbox` | [narrow](steps-inbox-658.png) | [split](steps-inbox-1198.png) | Inbox counts both (6 and 3), then filters show Your steps · 5 and Questions · 1. |

Pull requests and Go keep their own counts throughout. At 658 the Decisions toggle repeats the repo counts. For a repeatable preview from this worktree, set `DOCKET_STEP_SHOTS` to a fresh absolute directory and run `cargo test -p docket-window --lib owner_step_variants --locked`. It uses the real renderer offscreen and emits 2× PNGs; the attached copies are normalized to logical size. To try one surface in an isolated scratch instance, set `DOCKET_STEPS=tab`, `section` or `inbox` at launch. Click Cannot do to reveal a one-line reason and Cancel / Send reason. Done is a real write, not a demo button.

**UX critique (information density).** In all three first renders the instruction and follow-up looked alike and the copy line wasted a row at 658. Increased instructions to 16px, reduced Then to 13px, aligned ticket IDs with instructions and moved Copy onto the action line where space permits. All five actions fit at both widths. Scanning and progressive disclosure pass: stable right-hand actions, reason only on request. Tab: minor cognitive load from a fourth colored dot, offset by direct navigation and matching order; priority passes. Section: major priority issue. Removed a duplicate heading and tightened rows so the question heading now peeks in at 1198, but answering still requires scrolling. Six “Questions” for one decision is misleading. Inbox: minor navigation cost; the two labeled counts explain the total without scrolling, but use another control row and a click. No floating step cards.

**Draft choice (not filed):** Where should actions only you can take live? A. Your steps, a separate Decisions tab with its own repo count. B. Above the questions, with both counted as Questions. C. Inbox, with a shared count and separate Steps and Questions filters. I recommend A: you can tell whether you need to do something or make a decision before opening the repo. Compare the narrow and split captures above.

## Record and commands

`docs/specs/docket.md`: record, not steering or derived data. The request and outcome must survive the session. Main checkout `steps/<id>.json` beside questions; include these files in Git like answers. Fields: repo prefix, random step ID, optional ticket, instruction, then, optional copy, asking Herdr terminal, created, state, optional reason and resolution time. Any non-closed ticket works. List defaults to open; show and list --all retain history.

```sh
docket step create 'Attach the drive' --then 'I will run the backup'
docket step create 'Run the migration' --ticket app-1 --copy 'just migrate' --then 'I will verify the result'
docket step list --json
docket step list --all --json
docket step show ID
docket step withdraw ID                # asking terminal only
# Owner only, not agent commands:
docket step done ID --owner
docket step cannot-do ID --reason 'Drive missing' --owner
```

**State-machine skeleton** (`crates/docket-core/src/repository/store/steps.rs`): the pure table returns effects. Creation writes Open. Open + Complete → Done [Publish, Notify]; Open + Decline → CannotDo [Publish, Notify], nonblank reason required; Open + Withdraw → Withdrawn [Publish]. Wrong roles and all later changes refuse. The common writer lock covers reread and atomic publication, not delivery. The existing coordinator resolver and guarded send deliver a pointer only, not private text. JSON reports delivered and a warning on failure. No retries after uncertain delivery.

Active owner holds become open steps keyed by ticket and hold timestamp. Reason becomes instruction, Then is “Resume ID”. No manual migration. Existing approval expiry rules apply until resolved. Resolution writes a durable terminal record and retires that hold under lock. The original hold commands still work. Linked open steps and active owner holds give `waiting_on_you` on approved, otherwise unclaimed tickets. They never inflate Go.

## Review against ba3764c57e4db6c0acf7042846f60e53bf49db14

**Standards:** Machine and effects in core; GPUI in window. No lint or protected configuration changes. Moved the legacy flag regression to the existing compatibility test after the product naming check caught the alias in a new file. No outstanding standards findings.

**Spec:** Both slices implemented. The CLI initially inherited the deprecated alias; a failing test reproduced it. Now both owner outcomes require the explicit owner flag. The permanent surface and skills rollout remain out of scope. Configured-only routing depends on docket-btb as directed; this branch calls the existing resolver without adding a competing policy.

**Risk:** At-most-once notice attempt, not guaranteed delivery across a crash. `tests::owner_steps ... ok` checks one send per outcome, none on withdrawal/repeat, failed send saved without a retry, no private reason sent, and old hold pickup and retirement. `tests::blocked_ticket_and_owner_flag_boundaries ... ok` and both core step tests pass. `input_tests::wake::owner_step_variants ... ok` checks counts, real hitboxes, opening/cancelling the reason field and completing a step at both widths. No live owner repo, clipboard or real notice delivery tested. As with any two-file change, interruption between saving legacy history and removing the steering file could leave a stale hold; inspect `docket hold --list` before releasing one. No native scratch windows launched; the only docket client observed was PID 1214002, regular runtime, not ours.

## Handoff

`feat/docket-ghb-owner-steps` clean, no push or PR. Commits:

- `ca99276546a0b351e91adb2c9ba607974fc69f99` ticket first
- `227518d967c7c0b62fb00e883b5b146fe320df19` record, CLI, tests, spec
- `f0acd521642bb7e192f2e4a8d810f3db3fce8638` preview variants and fixture
- `8170e52baac724d890826150627f735fa6e82bdc` explicit owner and unused-store checks
- `141389e95682b30896f5dba1cb52166bc8f6c9e0` compatibility regression coverage

`docket check`: valid, pre-existing stale Go warning on closed docket-b1n left alone. `git diff --check` clean. `scripts/gate.sh` with both switches unset exited 0. Tail:

```text
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

text guard ok (321 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.265s

OK
```
