# docket-u03 — ready for coordinator review

Branch `fix/docket-u03-no-pull-request-questions`, clean. Base `2837f7ccccde59d6fc7167df1fef518c5ecd0f16`.

- `d1417ed0d2f0e9732517afac704aad526ef4d3de` supplied ticket
- `d60ec503b9a38a1891554439b123b4555ecbb097` CLI refusal, tests, help, skill and README

## Rule

`question new` refuses `--pull` outright, including bare and inline forms. Otherwise it requires both a GitHub pull URL in title, ask or any evidence item and a whole word merge, approve, land or ship (case-insensitive) in title or ask. Before checking missing ticket/ask or writing anything, it exits 2 with stderr directing the agent to the Pull requests tab, owner chat or adding the repo. No configuration lookup for URL matching.

## Verification

Reproduced on base using scratch CLI tests: the abbreviated planted case gave an unrelated subject error, and the complete ticket question exited 0 and created an open question. Both now get the correct refusal. `cargo test -p docket-cli --no-default-features --locked --test questions` passed all 18 tests. The full gate also covers the added inline flag and repo named `pull` cases. Checked rendered help and `--skill`. `docket check` valid, existing stale Go warning for docket-b1n. `git diff --check` clean. No live window opened or real owner actions taken.

`scripts/gate.sh` exit 0 after fixing an initial Clippy test assertion. Log: `target/u03-gate.log` in the build checkout. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
...
test tests::platform_names_stay_in_platform ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

text guard ok (260 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.281s

OK
```

## Standards

Ready. Host-specific logic stays in core forge. No state, protected file, dependency or lint changes. No findings.

## Spec

Ready. Negative CLI tests cover all four verbs, all URL locations, repeated evidence and the planted case. Positive tests cover publication choices citing a pull, substrings, branch merges without URLs and unrelated hosts. This is the specified lexical test, not semantic intent detection. No findings.

## Risk

Ready. The window calls `Questions::approve_pull` or `accept_pull` directly (`crates/docket-window/src/pulls.rs`), not the CLI. No changes to approval storage, replay or exact URL matching. Level 4 proof from the gate:

```text
test tests::pull_json_and_check_need_no_ticket ... ok
test tests::merge_hook_input_matches_only_the_accepted_url ... ok
test input_tests::approve_pull_reuses_open_confirm ... ok
test input_tests::pull_description_approves_in_one_click ... ok
```

CLI tests read a window-created approval through `show` and `ls`, check reopening revokes it and reacceptance restores it. External hook policies and live desktop interaction were not tested; neither changed. Cheapest pre-merge check: rerun the CLI questions suite above.

Standards 0 / Spec 0 / Risk 0. No publication or ticket closure performed.
