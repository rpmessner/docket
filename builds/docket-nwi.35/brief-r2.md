# Brief: docket-nwi.35

## This build
- Ticket: docket-nwi.35
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.35-consumer-contract on feat/docket-nwi.35-consumer-contract
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.35-consumer-contract
- Base: 55b1b39a69c76835d2183edd9acc6d1a406de80d
- Report: ~/dev/utils/docket/builds/docket-nwi.35/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A docket release can no longer go live on a machine whose dispatch launcher or guard hook does not understand it. The owner calls this urgent: "w/o dotfiles/skills updates the docket changes alone will just break things". Docket states, as a small versioned contract, what its consumers must understand; a consumer declares the version it understands; and both an install and the scheduled updater compare the two before the new docket goes live, holding back with the name of what is behind.


## This round
Main now passes the full gate: docket-p9m.19.9 merged as pull request 506 (`a5152365`). Your work was reviewed and accepted; only the gate is missing.

1. Fetch and merge `origin/main` into your branch, with a plain merge commit. Resolve small conflicts yourself. If a conflict needs a design decision or is more than about 30 lines, stop and tell me.
2. Rerun your focused tests.
3. Run the final gate from your brief's Done when once, from the main checkout's root. The gate takes turns through the gate queue, so waiting is normal.
4. Write `report-rN.md`, the next free number: the merge commit, the test and gate results, and anything that changed. Send `[<ticket> report] PATH`.

Don't push or open a pull request. The machine is loaded: keep the `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3` prefix.

## Read first
- `AGENTS.md`; `docket show docket-nwi.35` in `~/dev/utils/docket`, including both notes (the owner's words and the four read-only findings).
- The two incidents the ticket describes: a new pickup value (`granted`) a launcher did not accept, and new project settings keys a guard hook did not know.
- The updater: `scripts/updater.py` (`Waiting('Fork')` and `Waiting('Hook')`, line 41 and around 287), `scripts/updater_schedule.py` (`NoopComponents`, passed to the scheduled job at about line 740: it stages and verifies nothing, so nothing ever raises those waits), `scripts/managed.py`, `scripts/updater_checks.py`.
- How a waiting machine already reads on the desktop: `crates/docket-core/src/checkins.rs` (`ErrorCode::WaitingFork`, `WaitingHook`, "Waiting for fork. Still on …", "Waiting for hook update. Still on …"). These states and their wording exist; this build makes the scheduled job reach them.
- What consumers read today: `docket ready --go --json` (pickup values), `docket guard paths --json` (settings keys the hook protects), `docket capacity --json` and `docket slot` output the launcher reads. In the skills repo, read only: `skills/dispatch/scripts/hc-contract.py` (how the launcher already pins the Herdr version it was checked against) and where `launch.py` and `go-state.py` read pickup values. Change nothing outside this repo.


## Tickets
docket-nwi.35

## Skills
- `tdd`: failing tests first for each line under Done when (Rust tests for the contract statement and its drift check; the scripts' Python tests for the updater and install comparison, with fake consumers).
- `codebase-design`: the contract is one small declared table in one place, not scattered constants.
- `verify-before-claiming`.


## Decisions already made
- The contract is data: a version number plus the enumerated values consumers depend on (every pickup value, every settings key `docket guard paths --json` reports, the JSON field names the launcher reads). `docket contract --json` (or the nearest fitting existing command) prints it.
- The drift test is the point: a test fails when a pickup value, a reported settings key or a listed field changes without the contract version being raised. Derive the values from the code where the language allows, so the list cannot be edited to match.
- Where a value is replaced, the old one keeps working for one contract version.
- A consumer declares what it understands with a small file it installs at a fixed, documented path per consumer (launcher, guard hook), holding the contract version it was checked against. Missing file reads as "declares nothing".
- Compared in two places, before the new docket goes live: the manual install path (the documented install commands and `scripts/mac/install.py`) warns loudly and names the consumer and what it must learn; the scheduled updater does not switch to the new build and reports the existing wait (`Waiting('Hook')` for the guard hook, `Waiting('Fork')` for the launcher's skills checkout), with the name of what is behind in the check-in so the desktop shows it. Replace `NoopComponents` in the scheduled job with a component that does this comparison and nothing else: it must not fetch, build, run or replace anything new.
- A first run of the new docket with a consumer behind (`docket ready --go`) says the same thing once, on stderr, without failing the command.
- No new look in the window: the two waiting states and their sentences already exist. If naming the consumer needs different words there, stop and tell me; a change to what the window shows needs the owner's pick.
- This build stops a bad install; it does not bring a machine's skills or dotfiles forward. State in the report what a machine's coordinators must do when the wait appears (which file to install, which version to declare), so I can route that to the skills and dotfiles coordinators.


## Scope and boundaries
- The contract in `crates/docket-core` and `crates/docket-cli`; the comparison in `scripts/` updater and install code with their tests; README or `docs/` for the consumer file's path and format. `scripts/` is a protected path and the owner approves the pull request: list every protected file you change. Do not touch `scripts/gate.sh`, `scripts/gate_slot.py`, `scripts/guard*`, `scripts/lint_floor.py`, lint tables, `guard/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- The launcher and the hooks live in the skills and dotfiles repos: change nothing there. Say exactly what each must add (file path, contents) so their coordinators can file it.
- Never contact the owner's Mac or run anything there. No machine names, account names, paths or project names from that machine in any file, commit or report.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings: docket-e7x.4 (also in `scripts/`: the updater's build step under launchd, its error logging, and the enrollment alias; expect to meet it at merge in `scripts/updater.py` and keep your change to the component comparison), docket-ys4 (Board and Backlog tab), docket-nwi.30 (slot ranks), docket-xg4.46 and docket-xg4.35 (pull requests tab).


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- Tests pass for: the contract prints with its version; changing a pickup value or a reported settings key without raising the version fails a test; a replaced value still works for one version; an install with a consumer behind names it and what it must learn; the scheduled updater with the launcher behind does not switch and checks in "waiting_fork", with the hook behind "waiting_hook", each naming what is behind; with matching versions nothing is said and the update proceeds; a missing consumer file is treated as behind.
- Final gate from the main checkout's root (it reads your branch and takes a machine-wide gate slot; a timeout spent entirely queued is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.35 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.35 report] PATH`, with the contract's first version in full, the protected files changed, what skills and dotfiles must each add, and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.35 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.35-consumer-contract. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
