# Brief: docket-e7x.4

## This build
- Ticket: docket-e7x.4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-e7x.4-updater-build on fix/docket-e7x.4-updater-build
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.4-updater-build
- Base: 55b1b39a69c76835d2183edd9acc6d1a406de80d
- Report: ~/dev/utils/docket/builds/docket-e7x.4/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The Mac's scheduled updater can build docket by itself under launchd, a failed build leaves its reason in the updater's log, and enrollment refuses the pinned desktop's own name as this machine's alias. Today the first check-in from the owner's Mac was accepted but reported stage "failed", error "build", with nothing in the log, and the Mac is registered under the alias "desktop".


## Read first
- `AGENTS.md`; `docket show docket-e7x.4` and `docket show docket-e7x.2` (the earlier fix that gave the LaunchAgent an absolute `hc`) in `~/dev/utils/docket`.
- `scripts/updater.py` (the build step and how its failure is caught), `scripts/mac/install.py` (`cargo install` at line 56, `CARGO_ROOT`), `scripts/schedule_os.py` (the LaunchAgent plist), `scripts/updater_schedule.py`, `scripts/enrollment.py` and `scripts/bootstrap` (the alias prompt and `valid_alias`), and their tests (`scripts/test_enrollment.py`, `scripts/mac/test_*.py`, `scripts/mac/checks.py`, `scripts/mac/check.sh`).
- What was observed on the Mac, read-only, by the Mac checks session: the LaunchAgent's PATH is `/usr/bin:/bin:/usr/sbin:/sbin`; git is found there, cargo is not; `--hc` is passed absolute. The cargo cause is inferred, not proven, because the failure is not logged: prove or disprove it in a test that runs the build step with exactly that PATH.


## Tickets
docket-e7x.4

## Skills
- `tdd`: one failing test first for each line under Done when, at the scripts' existing Python test seams (fake commands on a controlled PATH; no real cargo build needed).
- `diagnosing-bugs` for the build failure: reproduce with launchd's PATH before fixing.
- `verify-before-claiming`.


## Decisions already made
- Treat cargo the way docket-e7x.2 treated `hc`: resolve it once, at enroll or install time, to an absolute path that survives a toolchain update (the executable link, not a versioned install), record it, and have the scheduled run use that. Do not widen PATH broadly in the plist if recording the tool does the job; if only a PATH entry can work (for example cargo needs rustc beside it), add the narrowest entry and say why in the report.
- A failed build prints the command that failed and its error output to the updater's stderr log, and the status still records stage "failed", error "build". No secrets or tokens in the log.
- Enrollment refuses an alias equal to the pinned desktop's name, with a message that says the alias names this machine. Reword the prompt so that is clear at the point of asking. Whether an existing enrollment with that alias should be reported by `scripts/bootstrap --check`: yes, as a plain line saying to revoke and enroll again with this machine's own name.
- The updater must not gain any new thing it fetches, builds, runs or replaces.


## Scope and boundaries
- `scripts/` updater, enrollment and Mac install code and their tests, and README or `docs/` lines that describe enrolling. `scripts/` is a protected path: that is the point of this ticket and the owner approves the pull request; list every protected file you change in the report. Do not touch `scripts/gate.sh`, `scripts/gate_slot.py`, `scripts/guard*`, `scripts/lint_floor.py`, lint tables, `guard/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- You are on Linux. Never contact the owner's Mac, and never run anything there; macOS behaviour is checked later by the Mac checks session at your final head. Say in the report exactly what that check should run and expect.
- No machine names, account names, paths or project names from the owner's Mac in any file, commit or report: use made-up names.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (55b1b39a). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-xg4.46 and docket-xg4.35 (window, pull requests), docket-nwi.30 (slot ranks), docket-2tn (badge counts). None touch `scripts/`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: the scheduled build step run with PATH `/usr/bin:/bin:/usr/sbin:/sbin` finds cargo and reaches the build (it failed before); a build that fails leaves the failing command and its error in the log and reports stage "failed", error "build"; enrolling with the desktop's name as alias is refused with the new message; `--check` on such an existing enrollment says what to do.
- The scripts' own test suites and `scripts/mac/test_check.py` pass.
- Final gate from the main checkout's root (it reads your branch and takes a machine-wide gate slot; a timeout spent entirely queued is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.4 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-e7x.4 report] PATH`, with the protected files changed, what the Mac check should run, and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e7x.4-updater-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
