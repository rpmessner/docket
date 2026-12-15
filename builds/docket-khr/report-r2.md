# docket-khr — Inline machine registration

The plus button follows the scroller on both desks when Herdr is available. The name and SSH address stay in memory. Add runs in the background; a fresh matching connected route confirms the addition. Selection stays put. Cancel closes the draft, not a registration already sent to Herdr. No second list, login, installation, rename or removal.

## Try it

Native GPUI, no web app, browser checks, preview unit/owner/URL, database, seed, walkthrough JSON or video. No live window or scratch terminal started. In the build checkout, reproduce the fake trial without changing any machines:

```sh
DOCKET_MACHINE_SHOTS=$(mktemp -d); export DOCKET_MACHINE_SHOTS
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib -- inline_machine closing_a_pending_check
printf '%s\n' "$DOCKET_MACHINE_SHOTS"
```

After coordinator installation, press **+** after the machines. Check that Name gets focus, Tab moves to SSH address, Cancel and Add, and Escape closes the row. Only for an intended new machine with working SSH and Herdr, enter the name and address and press Enter. Expect a checking line, then confirmation and a new button without a switch. If listed but not connected, follow the inline instruction. A connection does not install docket or configure projects.

## Herdr probe findings

`hc 0.1.23` help lists `machine add --name NAME TARGET`, an opt-in `--install`, and a separate login command. The shell guard blocked the cleanup help command before any add. Coordinator explicitly forbade live probes, approved fake-only testing and extended scope to the isolated core client. No live machine changes attempted. Use the documented JSON stderr error.message, and always re-read the directory. A retained entry remains visible; never forget it.

`hc machine add --json --name NAME TARGET` is the only write docket makes to Herdr for this flow. Core uses the isolated client with null stdin/stdout, piped stderr and SSH askpass disabled. Twenty seconds allows DNS, SSH negotiation and slow remote startup before killing/reaping the client; the separate fresh directory read has its own two-second limit. Fake tests checked exact argv, non-TTY streams, EOF, malformed success output, structured refusal, timeout, invalid options and embedded credentials. Directory cases covered connected, wrong name, needs_login, missing client/directory, refusal with and without retained route, and duplicate. No live add was run.

## Evidence

Under `/home/rpmessner/dev/utils/docket/builds/docket-khr/evidence/`:

- `open-658/before.png` → `open-658/after.png`
- `open-1198/before.png` → `open-1198/after.png`
- `result-658/before.png` → `result-658/after.png`
- `result-1198/before.png` → `result-1198/after.png`

Offscreen GPUI header crops at 2×, same width and fixture before and after. Base b4422b3 with only fixture/test additions. Open: Local, three machines, one remote with form. Result: checking, failure, connected after retry. The first two result panels before the change show the same desk since no form existed. Eight distinct PNGs, also distinct from all four designs (12 unique SHA-256s); 1316×1326 and 2396×1326.

Coordinator review: the `open-658` base showed all of `beta 1`. The plus caused the clipping. The new regression assertion failed on the previous head and now passes. `view/picker.rs` measures the small-project header, trims picker padding when tight and limits the initial scroll viewport to whole buttons when necessary. The new narrow picture shows both buttons in full; an overflow fixture also checks that the next button starts outside the viewport. Scrolling itself remains free. Checking, failure and success now use bundled 15 px Lucide loader-circle, x and circle-check in the theme’s yellow, red and green. Re-captured all four after images, kept the original base images, and checked the 12 distinct image hashes again.

Differences from the static mockups: no numbered captions, dark separators and more desk content to show displacement. The fixture has alpha/beta instead of Atlas, real badges and scrolling. These move the plus horizontally. Native font, padding, borders, field heights, button widths and colors differ slightly; the plus is text. Failure capture refocuses Name with caret. Success occupies a temporary row above the desk.

## Review against b4422b33346295466baadca6cd6e9e33575e0d7f

Standards: reviewed 4b9d209 and a8f8bc4. No open standards violations. `machines/add.rs` declares all five states, effects and refusals; the TABLE test checks all 30 pairs. The client uses typed JSON and shares the bounded drain, wait and reap functions with existing reads. No lint exemptions or dependency changes.

Spec: compare the revised coordinator contract and Inline mockups. Important: `view.rs::root_keys` and `machines/view.rs::machine_root` suppressed desk keys for as long as the row was open, even when the user focused the desk. Fixed by limiting suppression to form focus. The keyboard test and delayed reply test cover both desk types. Login and installation remain outside scope.

Risk: no saved-view or wire schema changes. The important invariant is that a late completion updates directory truth but cannot submit or overwrite a reopened draft: `closing_a_pending_check_does_not_redirect_a_late_reply` passed with laptop selected. A directory epoch discards polls started before the add response. Existing connected names cannot turn a duplicate refusal into success. The fake client test exercised a timed-out process and checked nonterminal streams and exact arguments. Minor risk: Herdr error messages can be much taller than the row. Fixed by flattening controls and limiting the displayed message to 240 characters. No real SSH trial or judgement of remote setup.

Verdict: ready for coordinator review. No open Critical or Important findings. The live trial and minor visual differences above remain.

## Commits and verification

- `4b9d209031680624d9cd4bd2ad55bb9b4b075970` bounded client and fake process tests
- `a8f8bc4c7c6a020fd2aa59faf7d7fdf9e8bf0b94` inline flow, tests, docs
- `f77999a636dbcb31029795398ae8dd40ee55dd91` review fixes and test lint
- `88bde8a69570ba09d01bd576286d444ffca9d7e7` coordinator review: Lucide status icons and whole project buttons. No new assets or dependencies. The sizing change uses the same measurement seam as the existing large-project picker; focused project and machine tests passed.

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 on the single rerun after coordinator review. Workspace: 735 passed, 0 failed, 0 ignored (411 window). Final log `.pi/khr/review-gate.log` in the build worktree:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (740 tests, 0 expectations)
Ran 10 tests in 0.233s
OK
```

Main checkout `docket check`: valid, no errors. Build checkout `git diff --check` and `git status --porcelain`: empty. No push or PR. No scratch terminals to retire. The coordinator owns publication and ticket closure.

## Not verified

Real Herdr output, exit status and persistence on success, unreachable, needs_login and duplicate were not observed. The owner's first real add is the trial. No real machine addressed, no visual desktop trial or cross-platform run.
