# docket-mko — ready for coordinator verification

Branch `feat/docket-mko-park-project` at `003d7d0`. Commits: `03cec4d` owner config, routing and CLI; `9e899ac` picker, views, alerts and docs; `4461cd2` integration merge through `d602dfe`; `003d7d0` stale polls and all-parked view. No push, PR, install or real project changes. Only the pre-existing `tickets/docket-mko.md` worktree edit remains unstaged. Ticket claimed in main; close-out belongs to the coordinator.

The owner can park or bring back a listed checkout. User config stores canonical main checkout paths in `parked`. Pins, tickets, questions and Go marks are unchanged. A parked project remains openable, with its name and status in the footer. All projects excludes it except for labelled pull requests. The picker uses **Park** and **Bring back** on the project row (Fitts’s law: the action is beside its target). No new work is offered by capacity; no active build is interrupted.

## JSON for skills

- `coordinator --json`: each parked checkout's top-level value is exactly `{"source":"parked"}`. No `address` or `global_address`. Skip, do not fall back or warn. Global source unchanged.
- `stalled --json`: `{"tickets":[],"skipped":[]}`. No new kinds.
- `capacity --json`: new `status` value `"parked"`, `next: []`, `excluded: null`. `running`, `repo_running`, `ids`, limits and `remaining` retain their normal meanings, including running builds. Do not dispatch even with spare slots.
- `park --owner --json` returns `true`; `unpark --owner --json` returns `false`. No remote protocol change. README and spec decision 48 document the behavior.

## Evidence and review against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4

- Standards: fixed typed JSON tests, function lengths and lint findings. Parking uses a four-cell FSM and existing locked config editor. No lint exemptions. The integration merges include unrelated lqi.1 and qki changes, not part of this build's edits.
- Spec: reproduced missing command, missing picker action and offline route before implementation. Fixed badge totals, overflow, combined ticket selection and direct asker bypass. CLI fixture covers refusal without `--owner`, all three reports, a running build and restored eligibility. Fake Herdr test covers ready, question and desktop silence with a live coordinator. Headless GPUI tests exercise both actions, opening, pinned overflow, questions and labelled pulls. Inspected six 2× PNGs in `/tmp/docket-mko-final/`: `{658,1198}-{before,parked,pulls}.png`.
- Risk: fixed an older poll potentially restoring stale coordinator links after a picker click. Scratch CLI probe: held `config.lock` refused the edit; two parks from a linked worktree produced one main checkout path, then unpark yielded `parked = []`; comment and `global=4` survived. Existing `--owner` is an assertion, not authentication. No changes to coordinator fallback or question approval rules. As with other config edits, an open window observes CLI edits on refresh; already sent notices cannot be recalled. No open Critical or Important findings.
- Main checkout `docket check`: valid, no errors. No Herdr test terminals or desktop windows started. No browser, preview unit, URL, database, walkthrough or recording applies to this native window.

Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output: `/tmp/docket-mko-final/gate.log`. Window 309 passed, 0 failed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (517 tests, 0 expectations)
Ran 10 tests in 0.263s
OK
```

## Try it

After the coordinator installs the build, open the project picker and click **Park** beside a project with waiting items. Its shortcut and counts disappear. Open it under **Parked**; the footer names the project. In **All projects**, check that its tickets and questions are gone but its labelled pull remains on **Pull requests**. Click **Bring back**; the original items and pin should return. The command equivalents in a listed checkout are `docket park --owner` and `docket unpark --owner`.

For a made-up-data replay without changing any real project, run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --lib parked_` in this worktree. Expect three passing tests. Remaining work: coordinator publication and owner trial.
