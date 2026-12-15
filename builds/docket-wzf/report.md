# docket-wzf · Spec and design pass

Commit `e07442401d4f213b98d85a50f5b3929ea6c30571` on `feat/docket-wzf-work-approval` adds `docs/specs/work-approval.md` and a pointer in `docs/specs/docket.md`. No feature code. The render spike is gone. The pre-existing untracked ticket copy remains untouched. No push, PR or close.

All decisions settled. The owner chose B, highlighted scope, on the second pass (docket-q-ac12efa034767819). The spec records all seven question IDs, including the request for realistic wrapping. Every new ticket needs all six parts. Refuse incomplete filings at the command, give the agent the retry instructions and refuse direct Go through any route. Existing incomplete tickets stay visible. Existing and inherited Go remain unchanged.

## Try it

Open `/home/rpmessner/dev/utils/docket/builds/docket-wzf/design.html` locally. Compare A and B at 658 and in the 1198 split view. Use Top and End to see the real viewport. The long risk runs in full before Approve. The two-gap card has no Approve. The short chore and collapsed first round remain. These are offscreen renders of invented data, in the current look. Apply the Herdr styling once docket-jei lands. No preview service, database, recording, desktop window or scratch terminal.

## Evidence

- Used `input_tests::new_decisions::new_backlog_decisions` and its offscreen capture path. The test exercised existing actions, not proposed functionality. Checked pixel equality in overlapping regions before joining tall captures. Verified all 47 relative PNG paths and viewed the page in headless Chromium.
- Checked the example and three ticket bodies for headings, order, answers and Yes/No, all question IDs and both spec links. `docket check` in main: valid, zero errors, 30 existing warnings on final run.
- Ten recent tickets: the first line made the main request reasonably clear for 1cb, kln and nf6, but not enough to approve scope. oa6, jei and 1ob led with the problem, lqi.22 with test failures, lqi.19 and n63 with test details, of9 with a cutover whose risks came later. None exposed both boundaries on the existing card. av0 showed why that matters: its PR disclosed the warning-colour loss under Not verified.

## Review against 900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3

- Standards: clean two-document diff, `git diff --check` passed. No new stored state or machine. No open findings.
- Spec: replaced short-only comparisons with wrapped examples, added exact diagnostics and three copyable ticket bodies. No open decisions or gaps in this pass.
- Risk: confirmed with a path-excluded `git diff --exit-code` that nothing outside the two specs changed. The future command will break title-only callers. Slice 2 covers caller updates, atomic refusal and preservation of Notes. The validator cannot prove truthful scope. Runtime enforcement and Herdr styling are future work, not claims of this pass.

## Gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 at the committed head. Rust test summaries: 582 passed including the boundary rerun, 0 failed, 0 ignored. Full log in the worktree at `target/wzf-gate.log`.

```text
lint floor ok (68 entries, 6 crates)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
text guard ok (586 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.279s

OK
```

Next: coordinator can file the three slices from the spec. No build tickets created here.
