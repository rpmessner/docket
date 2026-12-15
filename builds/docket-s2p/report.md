# docket-s2p — ready for coordinator review

Branch `feat/docket-s2p-new-needs-decision`, HEAD `2d892b7`. Commits: `bb134f7` core, `f7f0f25` window, `ad7b637` integration merge (4cd4dfc), `2d892b7` review fixes, tests and docs. Not pushed. The two pre-existing untracked ticket files remain untouched. Main ticket in progress; coordinator owns close-out.

## Try it

After install, select docket → Go. Look for **New, needs your decision** above approved and legacy rows. Examples from the main checkout at report time: docket-mko (park a project), docket-vpx and docket-ftn, if still undecided. The migrated docket-dnc belongs in Backlog instead. The Go and project badges count new plus legacy decisions. Click a title to read it. **Keep in Backlog** drops the count by one and puts the ticket on Backlog. **Undo** brings it back. **Approve** reopens and marks Go, so try it only on work you want picked up; Undo cannot recall a build. No terminal approval, question or step needed.

Suggested labels are the ones shown above. Native GPUI, no browser, preview unit, URL, DB, walkthrough or video. Captures are headless, made-up alpha/beta projects. Before: `/tmp/s2p-before-658.png`, `/tmp/s2p-before-1198.png`. After: `/tmp/s2p-after-658.png`, `/tmp/s2p-after-1198.png`. Comparison `/tmp/s2p.png`. Beta and Go both change 1 → 2; the old row is still present. Reproduce after captures by setting DOCKET_DECISION_SHOTS to an empty scratch directory and running `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-window --locked --lib new_backlog_decisions`. No terminals or desktop windows started, none to retire.

## Behavior and evidence

Deferred stays deferred. No keep record, conflicting Go or dated parking evidence means New. In ## Notes, valid dated `owner: Backlog`, `owner: Backlog: …`, `owner: deferred`, or `docket: Backlog:` for Go removed from an ID, Undo removed Go, Go approval undone, Epic … parked or park-unmarked count as decided. Undated, Created without an approved epic and Deferred by request do not. No migration. Keep writes by=owner and a UTC timestamp to `<git common dir>/docket/kept/<id>` under the shared lock, not to Git. Only the existing owner interface can keep or approve. Approve uses MarkGo triage. Epic count is open descendants, not a promise to reopen parked children. A project arrival batch sends one desktop notification and one `[docket] needs your decision in Go: …` line via the existing coordinator route. Existing tickets on first load do not cause a flood.

Red: rendered badge stayed 1 instead of 2; recording Herdr got no line for two filings. Green: `new_backlog_decisions_survive_reload_and_undo`, `new_backlog_decisions` at both widths and `new_decision_batch` (one desktop notification and one line across two refreshes). Main `docket check` valid, no errors. Spec decision 36 and README updated.

## Standards

Reviewed against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2 in this session. Extended the existing decision and alerts tables; moved startup suppression into the latter. Extracted step fixture setup to stay under 100 lines. No lint or guard exceptions.

## Spec

Fixed legacy test fixtures that assumed undated deferred meant owner-parked, including two step tests caught by the first full run. New rows are excluded from Mark all go. Tested title, badges, both decisions and undo. Hick’s law: only the two direct choices on a New row. Remote answers, tab rename and sibling work excluded per brief.

## Risk

Fixed stale approval after a concurrent keep by checking eligibility under lock; tested stale keep/approval and missing owner authority. Keep undo checks checkout and timestamp. A later owner park takes precedence over old keep metadata. Existing role assertion and historical note trust unchanged; no new CLI verb, ticket schema, wire or shared config changes. No open critical or important findings. Remaining: coordinator publication and install, owner trial.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exit 0. Full log `/tmp/s2p-final.log`.

```
test result: ok. 297 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.04s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (491 tests, 0 expectations)
Ran 10 tests in 0.260s
OK
```
