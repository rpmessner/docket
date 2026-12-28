# docket-n0r.9: merge main after #632

Fetched `origin/main` (`b186180bfef4e12efb36c2333f20dc872e00e392`) and merged it into PR #633 as `19f991bab0bac15b059054aae69c7a2201179260`. The worktree is clean. Nothing was pushed.

## Conflict resolution

- `crates/docket-core/src/settings/store.rs`: kept the sync module and the new per-ticket rules exports.
- `crates/docket-core/src/repository.rs`: kept main's shared `Store::following` lookup and moved the branch's checkout binding into that lookup, in `settings/store/ticket_rules.rs`. Go, ticket-rule previews and `repo rules` now read the same sync-aware project settings. The pull verdict still refreshes settings before deciding whether it can merge without Approve, then applies ticket rules.
- `crates/docket-cli/src/args/tests.rs`: kept parser cases for both command sets. No tests were dropped.

Settings still draws the same badges, banners and History. #632 adds a ticket drawer and shares the label helper; it does not change what the project settings screen draws. The existing evidence was left intact. No scratch windows were opened.

## Verification

All Rust commands used `nice -n 19`, `CARGO_BUILD_JOBS=3`, and `--locked` where supported.

| Command (after `cargo`) | Result |
| --- | --- |
| `test -p docket-core --lib` with `settings`, `repository`, `rules`, and `pull::receipt::store::tests` in separate runs | 91, 15, 32, and 28 passed; filters overlap |
| `test -p docket-cli --no-default-features --test settings --test contract --test guard` | 20 passed; rerun with the correct `contract` target after Cargo rejected `consumer_contract` |
| `test -p docket-cli --no-default-features --bin docket args::tests` | 2 passed |
| `test -p docket-window --lib` with `settings` and `ticket_rules` in separate runs | 34 and 1 passed |
| `clippy --workspace --all-targets -- -D warnings` and `fmt --all --check` | Passed |

`git diff --check` passed. `docket check` returned valid with no errors and reported existing checkout warnings. A CLI probe with two machines and a scratch bare Git remote verified that a disputed Approve rule still beats a looser machine exception, that an agent cannot lower it, and that a stricter ticket Go rule takes effect without clearing the sync disagreements.

The `verify-merge` skill's four Python unit tests passed. Its end-to-end harness exited 0: all 12 followed-project cases and the Python, shell and Pi guard checks reported zero discrepancies. Logs: `/var/tmp/docket-n0r.9-r8.Zpa2x1/`.

The full gate was left to publish as requested.
