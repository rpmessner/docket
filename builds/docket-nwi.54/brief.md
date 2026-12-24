# Brief: docket-nwi.54

## This build
- Ticket: docket-nwi.54
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.54-contract-ids on fix/docket-nwi.54-contract-ids
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.54-contract-ids
- Base: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c
- Report: ~/dev/utils/docket/builds/docket-nwi.54/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
List the fields dispatch reads in docket's consumer contract so skills' launcher declaration (sk-xr6.73) is accepted. Ticket: docket-nwi.54 (`docket show docket-nwi.54`).


## Read first
- `AGENTS.md`; `docket show docket-nwi.54`.
- `crates/docket-core/src/consumer_contract.json` and `consumer_contract.rs` (the v1 rule: released fields can't be removed).
- The contract tests in `crates/docket-cli/tests/slots.rs` (around the `("capacity.granted[]", grant)` table) and `crates/docket-cli/tests/stalled.rs`, which check that each listed field is really printed.


## Tickets
docket-nwi.54

## Skills
- `tdd`: first add the five entries to the contract and run the contract tests. If a test fails because docket doesn't print a field, stop and tell me; don't add output. If the tests don't cover a path yet (for example a dict entry of `stalled.skipped[]`), add the fixture so they do, and show it failing before the field is printed or listed.
- `verify-before-claiming`.


## Decisions already made
- Add `id` to `capacity.granted[]`, `capacity.launching[]`, `slot redeem.launch` and `slot redeem --self`.
- Add `stalled.skipped[]`: `["id", "reason"]`.
- Keep each list sorted, as the file does.


## Scope and boundaries
In: the contract JSON and its tests. Out: any change to what docket prints.
Running siblings: docket-nwi.46 and docket-nwi.53 edit `crates/docket-cli/tests/slots.rs`; keep your test edits small and say in the report which lines you touched.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail on SSH from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Small.
- The contract tests find every new field in real output.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.54 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-nwi.54 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.54 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.54-contract-ids. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
