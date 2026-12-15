# docket-4bo.13 — Far coordinators

Branch `feat/docket-4bo.13-far-coordinators`, clean. `origin/feat/docket-dnc.37.3-split-desk` already integrated (`git merge`: Already up to date). No push, PR, remote machine contact, scratch terminals or desktop windows. Ticket in progress for coordinator verification and owner trial.

- `dbd709918a733f1b0700be5753174c169441e82f` — snapshot coordinator roles and history; check and execute versioned owner actions through the existing receipt book.
- `ec131e201fa6597d0ca82bb01a31075ab48a1898` — machine and project controls, local Herdr navigation, ended alerts, rendered tests and documentation.
- `c21b9c9f7bd6d068214e300c44f65c0dd4ec6b88` — separate Focus completion effects, exercise changed-address race and clarify wire docs.

## Launcher contract

Skills **sk-wrx is pending**. The fake implements `~/.claude/skills/dispatch/scripts/coordinator-start --headless --json [--fresh | --resume-from ADDRESS] REPO` with `--global` replacing `REPO` for the machine-wide role. A configured launcher overrides the default and must support the same contract. Start without recovery flags; Resume only the specified ended address, never silently fresh. Create or reuse a persistent labelled hc terminal without touching herdr-app. Exit 0 with only `{"address":"t8"}` on stdout (unqualified live address), otherwise nonzero and stderr. Docket bounds the launcher at 10 seconds inside the 15-second transport deadline, then verifies the live role and checkout. A failed verification is not proof that nothing started. Inspect Herdr before retrying.

## Try it

1. After sk-wrx lands, install the matching CLI on work_mac from the matching docket checkout with `cargo install --locked --path crates/docket-cli --no-default-features --force`. Use a disposable configured `repos` checkout, the updated launcher and an existing Herdr connection. No far desktop is required.
2. Here use the matching window build, run `docket ui`, select work_mac and pick the project. With no coordinator, click Start. Expect a confirmed qualified address and Focus. Click Focus and check that this Herdr shows the same terminal in the work_mac space. If the role changes or Focus fails, expect an error and refresh, not another launch.
3. In Go, use **Use this one** for an offered candidate. With an eligible previous hang-up (129 or 143), try **Resume coordinator** or **Start a new one** instead. Check the new live address. All projects shows that machine's global control; coverage names the global coordinator but never grants project Focus. Parked projects have no coordinator line. Pull requests and Go marks stay read-only.
4. Native GPUI: no preview unit, owner, URL, database, seed, browser walkthrough or video applies. Offline replay: create a new empty capture directory and set `DOCKET_MACHINE_SHOTS` to it for `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked --lib machines::`.

## Evidence

- `cargo test -p docket-cli --no-default-features --locked --test remote`: 7 passed. Scratch Git, isolated config, fake hc and launcher. Missing history, wrong returned address, stale version, duplicate ID, candidate validation and labelling, resume/fresh, global coverage including the dead-label warning and parking. No new command verb; the existing three-verb transport test passed.
- Rendered machines suite: 9 passed. Test clicks through project selection, sends, restarts the local answer store and reconciles fake receipts. The fake desktop records `do agent.focus --terminal work_mac/t7`; a replacement between clicks and verification records no command. Captures `/tmp/docket13-final/{658,1198}-{choose,starting,start-failure,started,focused,focus-failure,resume,resumed}.png`; inspected montage `/tmp/docket13-final.png`.
- `git diff 0f24a3bdce32b89b87827677279fd64ea53bf1c5...HEAD --check` clean. Main checkout `docket check`: valid, no errors; unrelated claimed-but-not-running docket-lqi warnings.

## Standards

Reviewed in-session against `0f24a3bdce32b89b87827677279fd64ea53bf1c5`. Fixed untyped scratch JSON and navigation completion using persistent effects. `machines/action.rs` now checks all 112 state/event pairs, including navigation without save or owner send. No protected changes or lint exceptions. No open standards findings.

## Spec

Fixed incomplete history being mistaken for absence, a missing global control for an empty configured list, and hard-to-see button borders. Reused local link, global, candidate and age logic. No open code findings. Declined to judge the live remote desktop, real launcher and owner experience across SSH: fake-only scope. Owner trial remains.

## Risk

Fixed the Focus test gap: the recording fake now exercises the same fresh-read comparison as production with a different terminal even under an unchanged version. The safety property is that Focus can issue only a qualified navigation command, and launching requires an explicit versioned owner action under the receipt lock. Gate: `test input_tests::machines::far_coordinators ... ok`, `test tests::coordinators::start_is_verified_and_never_replayed ... ok`. No session registry added. As for other actions, lost confirmation without provable completion can remain pending; no automatic replay. Use matching versions; older windows may not understand coordinator entries in the private answer journal. No live timing claim.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output `/tmp/docket13-gate.log`. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
text guard ok (543 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.270s

OK
```
