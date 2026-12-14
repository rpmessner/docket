# docket-w6z: pull approval design

Only `docs/specs/pull-approval.md` changed. Branch `docs/docket-w6z-pull-approval-spec`, commits `39aceda` (options and contract) and `4201ac9` (owner answers). Integration merge already up to date. No push, PR, ticket closure, child agents or scratch terminals. Pre-existing untracked ticket untouched.

Sent one round to t1fx. Coordinator relayed all answers: one dedicated receipt format (docket-q-88a102cd1dc3aebb), allow explicit watch matches only after both guards pass identical exact-version tests (docket-q-cf8903288794d3be), keep the word check (docket-q-0aaf023751e6a369). Proposed details include separate storage roots, no automatic conversion, reapproval for open pulls and no question reopen for new receipts. No code or guard changed. No Try it section: spec only.

## Evidence and guard contract

Fresh made-up beta #7 offscreen capture `/tmp/w6z.VPEgFU/beta-pull.png` inspected. One Approve on Local button. `all_projects_keeps_ticket_project_and_routes_decisions` passed and checked the target question store. No desktop window opened. Storage split confirmed in `pulls.rs`, `question/record.rs`, `pull.rs` and CLI `main.rs`. The critique's four checks include evidence membership, not subject equality. Pi delegates to Claude's shell hook; the Python check looks only at repos, not watched JSON. Filter is URL plus whole verb, not a blanket word ban. No evidence from a screenshot about how often agents asked.

Start after fq7, not instead of it. Its report records 12 external discrepancies; this design does not resolve them at runtime. Both guard paths must require a strict positive versioned live pull show result, unique configured origin, exact URL, open state and full live head equal to the window receipt and single server-enforced command pin. Refuse deferred execution, ambiguous input, any error or fallback. Trust local tools and protected files, not authenticated authorship. No live merge or independent guard run here.

## Review against a2617f64d81a3049d6184ea45f22a4620e24ce97

- Standards: one Markdown file, 114 insertions, diff check clean. No open findings.
- Spec: corrected four-field and independent-guard assumptions. Both formats, migration, Send back, remote ownership and all answers covered. No open findings.
- Risk: no runtime change. Addressed mixed-reader rollout, question evidence ambiguity, stale head races and watch policy in the design. External deployment remains unverified and is a blocker for implementation, not a claim of this spec.

## Proposed build slices for coordinator

1. **Read one approval receipt.** Implement the versioned validator, protected roots and live CLI verdict behind a staged cutover. Acceptance: exact owner/window URL and head pass in both stores; malformed, ambiguous, stale, unavailable, question-only and legacy cases never pass. History readable. Blockers: fq7 and companion guard fixes, owner file protection for new paths.
2. **Switch Approve and both guard paths together.** Publish once, refresh window and notices by URL, update instructions and shared Python hook, Pi error handling and verify-merge comparison. Acceptance: concurrent clicks publish once, old open pulls ask again, Send back is separate, no watch checkout writes, filter remains. Zero mismatches across positive and negative fixtures including racing pushes, empty stderr and duplicate pins. Keep merges paused during cutover and watch disabled until parity. Blocker: 1 and coordinated dotfiles/skills releases.
3. **Approve on the far machine.** Amend R11 and route the same decision through the far writer. Acceptance: one far receipt and notice per intent, no local copy, stale or disconnected requests cannot authorize; merge checks there. Blockers: 2 and remote pull actions.

## Final verification

`docket check` valid in main, unrelated claimed-ticket warnings. Optional `check --all` flagged eight existing nonstandard build paths under docket-dnc.24, docket-dnc.37.17, docket-dnc.44, docket-ds5 and docket-ghb. No changes there. JSON example parsed and head format checked.

Re-ran after owner answers: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exit 0. Full output `/tmp/w6z.VPEgFU/final.log`. Tail:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

text guard ok (511 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.294s

OK
```
