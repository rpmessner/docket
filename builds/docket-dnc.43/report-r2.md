# docket-dnc.43 — round 2

Branch `feat/docket-dnc.43-coordinator-roles`, clean at `0292d27`. No push or PR.

## Live notices: cause and verification

My earlier gate let a window test reach live Herdr. `input_tests::pane_pulls::decision_places_survive_reload_and_hidden_panes` reloads a configured model, then clicks Approve once at each of 520, 658 and 1198 px. It had no recording client. Unlike a disconnected fixture, the reloaded model could resolve the live global as fallback and deliver three question notices. This is the matching source for the three reported IDs ending `b5ed`, `2099`, `7b31`. I reproduced the exact message pattern against a recorder, not against t1dx: one resting recipient gets `answered` and two working recipients get `answered accept`, each with “This repo has no coordinator.” The original generated IDs weren't retained by the fixture, so this is behavioral attribution, not an ID trace.

There were read leaks too. `discovery::closed_stdout_does_not_turn_a_saved_edit_into_a_failure` depended on a working ambient listing: removing hc exposed the unavailable warning. It now records only ls against an empty listing. Other exposed paths included core Go checks, window refresh and delivery even with a mocked sender, CLI graph/check and indirect Git/PTY launches. No evidence of a second sender for these three notices.

- `0835039`: window fixtures pin the core client process-wide, including background work. Ordinary fixtures deny Herdr; recording children use an absolute regular script in their temp directory and check the runtime. Core unit tests default to denial; Go integration fixtures explicitly disable the client. Regression tests check PermissionDenied and the three recorded notices.
- `0292d27`: CLI subprocesses use scratch runtime/config and restricted PATH, failing if system hc is present. Recording fixtures put their scripts first. The Git-hook path also checks the binary directory. No manual hc under an altered runtime.
- With a fail-and-log canary named hc first on the parent PATH, `RUST_TEST_THREADS=4 cargo test --workspace --locked --no-fail-fast` exited 0, zero canary calls. A separate normal gate then passed. No live launcher or visible scratch window used for these checks.

## Integration and checks

- `cce7ae8` merged integration `25441be`, retaining decisions 42 and 43 in order. Questions, steps, holds, Go and limits are local to the Git common directory; tickets and notes stay tracked.
- `0e55993` isolated config across the 31 CLI launch sites audited. Reproduced the documents hook assertion at line 392 with deprecated scratch config: Git inherited warnings while direct check didn't. The hook is `exec docket check`, so both now use the same fixture and the regression verifies warning parity without suppressing the deprecation notice. Focused test and all 17 document tests passed.
- `53cb133` extracted coordinator output after integration took dispatch over Clippy's 100-line limit. No launcher or JSON behavior changed in round 2.
- `git diff --check` clean. `docket check` and all commit hooks valid with scratch config resolving sk-s2q. Existing stale Go warnings: docket-b1n and docket-dnc.42. No cleanup or owner edits.

`RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**, no other overrides. Selected output:

```text
test tests::repository_hook_rejects_a_broken_ticket_header ... ok
test input_tests::ordinary_window_tests_cannot_contact_herdr ... ok
test input_tests::pane_pulls::decision_places_survive_reload_and_hidden_panes ... ok
test result: ok. 256 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.64s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (431 tests, 0 expectations)
Ran 10 tests in 0.294s
OK
```

## Role contracts (unchanged from report.md)

| Repo state | Event | Result |
|---|---|---|
| Any | Unavailable / DeliveryProblem | Offline / Trouble |
| Any | Found / Fallback / Candidates / Empty / Hangup | Own / Covered / Choose / Uncovered / Ended; clear focus error |
| Covered, Uncovered | Start | Starting, launch repo |
| Own | Focus | Focusing, focus own terminal |
| Ended | Resume / Fresh | Starting, launch / launch fresh |
| Choose, Covered, Uncovered, Ended | Select current candidate | Choose, label |
| Starting, Focusing | Any action | Busy |
| Other | Start / Resume or Fresh / Focus / Select | NotEmpty / NotEnded / NotConnected / NotChoosing |

| Global state | Event | Result |
|---|---|---|
| Any | Unavailable / Found / Empty / Conflict / Hangup | Offline / Present / Missing / Several / Ended |
| Missing | Start | Starting, launch |
| Present | Focus | Focusing, focus terminal |
| Ended | Resume / Fresh | Starting, launch / launch fresh |
| Starting, Focusing | Any action | Busy |
| Other | Start / Focus / Resume or Fresh | NotMissing / NotPresent / NotEnded |

Repo: `coordinator-start --focus [--fresh | --expect ADDRESS] REPO`. Global: `coordinator-start --global --focus [--fresh | --expect ADDRESS]`, no repo, from home, named global. No option means start/resume. Focus only never retries as start. Global replies use `global: focused A`, `global: started at A`, `global: already running at A` or `global: last coordinator OLD ended by hang-up at TIME` then `global: resumed OLD at NEW`. See report.md for error and confirmation rules.

`docket coordinator --json` reserves `global`; never treat it as a checkout. Repo label → own, repo config → repo_config, no implicit agent adoption. Coverage supplies a notice recipient only, never a repo focus address:

```json
{"global":{"source":"global","address":"t99"},"/code/alpha":{"source":"covered","global_address":"t99"},"/code/beta":{"source":"own","address":"t42"}}
```

Owner migration, not performed: label a dedicated session outside checkouts `role=global-coordinator`, separate desired checkout sessions `role=coordinator`. Resolve conflicting assignments, verify distinct addresses in JSON, remove legacy `coordinator` and `[coordinators]` entries, keep launcher settings, run `docket check`. One release of warning-backed fallback.

## Try it

Open `evidence/roles-r2.png` beside this report. The 14 original PNGs at widths 658 and 1198 are in the same directory; all 15 files matched the captures byte for byte. Repo Start stays separate from global Focus; ended sessions offer Resume and Fresh. To exercise without touching real sessions, run `cargo test -p docket-window --lib --locked -- coordinator_controls global_controls ended_coordinator decision_places_survive_reload_and_hidden_panes ordinary_window_tests_cannot_contact_herdr`. Expect passing recording/denial tests, no live notices.
