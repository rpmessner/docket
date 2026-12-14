# docket-6ve — ready for coordinator review

Branch `fix/docket-6ve-merge-approval-help`, clean. Hooks passed. No push, PR or merge.

- `000dc552f7ae38162bf0e83e0ab9429831bd268c` supplied ticket
- `d70d09be423c27270bc0b2a9c57b1aa5e3e80728` help, skill and README

## Before → after

- `--skill`: “For merge approval, ask the owner about the pull request itself.” and `question new --pull … --title 'Merge?'` → “Open the pull request with ‘What to try’ steps in the body, then stop.” “Only the owner clicks Approve there.” “Do not run `docket question new --pull` or file any question for a merge.” Both notices and the verification rule follow.
- `question new --help`: first example `--pull … --title 'Merge?'` → `--ticket app-1 --kind choice --title 'Format'` (CSV or JSON). Leads with “The owner clicks Approve on the Pull requests screen.”
- README: “Approve records the owner's assent in docket” → retains that description and adds the screen-first coordinator workflow, hook, notices and JSON checks.

## Evidence

- `crates/docket-window/src/pulls.rs:273–364` and `crates/docket-core/src/question/store.rs:124–193`: Approve accepts an existing confirmation or creates an owner-accepted confirm with `pull` set to the URL. `question/record.rs:140–145` adds it to evidence. Legacy ticket confirmations can lack `pull`; the new guidance requires a matching `pull` before merging.
- `question/delivery.rs:54–56,94–122,197–211`: idle/working gets `[docket question <id>] answered accept. Run: docket question show <id>`; done/error gets `[docket question <id>] answered. Run: docket question show <id>`. No Decline button or decline action (`pulls/view.rs:276`, `question.rs:49`). A written no is `{"write":"no"}`, not approval. Closure is separate: `[docket] <repo> #<number> closed without merge` (`delivery.rs:169–183`).
- `crates/docket-cli/src/question.rs:108–135`: `docket question show <id> --json` exposes top-level fields. Check kind confirm, status answered, answer accept, pull exact URL. Read-only `merge-approval.py:25–36` checks confirm, answered, accept and URL membership in evidence, not pull directly. The window record satisfies it. The external hook's failure hint still suggests filing a ticket question; outside scope.

## Verification and review

Inspected installed before and built after (`target/debug/docket --skill`, `target/debug/docket question new --help`). No tests pinned the removed text. No child agents or scratch windows. `docket check` valid, existing stale Go mark warning on closed docket-b1n. `scripts/gate.sh` exited 0; tail:

```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

text guard ok (255 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.287s

OK
```

Reviewed against `0df3b2e548caf011916c35d275e78c68ee1f494e`. Standards: ready, text and ticket only, no runtime or protected changes. Spec: ready, all five acceptance items covered. No findings.
