# docket-4xg

`fix/docket-4xg-specified-check` is clean. Commits:
- 1b14bc1075978487a56d38fb1511e5460d8ae107 — validate specified changes against posted evidence.
- 67cf1e7af7245725dab643460077afeb35cc951a — fail closed on missing or mismatched origin and address lint findings.

The CLI and Pull requests review now recognize one `Design: Specified: the owner described the look` per specified ticket without the design label. Each needs its own named Visual changes and matching Before/After rows. The owner quote participates in the live review comparison. Picked options still require their own approvals. No window, ticket format, closeout or cap changes.

## Evidence

Both new tests failed first with `design ticket: missing`, `Specified:: Design: unexpected` and unapproved Evidence rows. Focused reruns passed (12 core review tests and 3 CLI verification tests). Final gate included:

```text
test tests::design::verification::specified_posted_body_at_the_screenshot_limit ... ok
test design_review::tests::specified_requires_the_same_named_pairs_for_publication_and_screen ... ok
```

The linked-checkout CLI test runs `pull check-body --json` on the posted shape with 8 changes and 16 pinned URLs and asserts exit 0, version 1, complete true and no gaps. It also rejects a missing declaration, foreign repository, design label and ordinary ticket. Core verifies screen and CLI agree on acceptance and images, including rejection of an extra row. Main-checkout `docket check`: valid, no errors, 7 existing warnings.

## Review notes

Compared with ae26861516cef16de0510fc1a3493e22f52cee38, in session.
- Standards: fixed first gate findings (discarded origin error, long review function, assertions). Reused existing visual parsing, change-name and GitHub origin validation. No open findings.
- Spec: raw 21m draft has no evidence table; 22 pairs would exceed 16 images. Per coordinator's revised acceptance, tested the posted shape at the limit instead. No outstanding code changes.
- Risk: the body cannot grant itself specified status or choose a trusted repository. CLI negative tests above exercise both boundaries; picked-option replay and proposal-image tests passed. No persistence, question transitions, merge policy or wire changes. No open findings.

Not run: live GitHub publication, image downloads or manual window. Coordinator will trim 21m to at most eight pairs, install and publish. No scratch terminals or windows started.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Full log `/tmp/4xg-gate2.log`.

```text
test result: ok. 621 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 143.03s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (1050 tests, 0 expectations)
Ran 10 tests in 0.309s
OK
Ran 23 tests in 0.006s
OK
```
