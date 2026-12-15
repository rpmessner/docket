# docket-lqi.1: macOS window spec

Commit `95c1840dcf3d079e3900807e6b38d401a36b4b34` on `docs/docket-lqi.1-macos-spec` adds `docs/specs/macos.md` and changes only the window non-goal in `docs/specs/docket.md`. No implementation, deployment, Mac probe, child sessions, scratch terminals or windows. Pre-existing worktree ticket changes remain outside the commit. Ticket claimed in the main checkout; coordinator owns close-out.

No Try it is possible for a spec. The first runnable check belongs to A below.

## Evidence and decisions

Reviewed the platform inventory and source, CLI launch path, window input, history, alerts and snapshot code, dotfiles install task and dot-6el findings. The pinned registry source for GPUI 0.3.0 confirms Metal headless support, Linux-only primary selection relative to macOS, and no Notification Center delivery outside a bundle. An ended Swipe maps to Navigate but does not establish that the system two-finger gesture works. Test that on hardware.

Sent the five recommendations together to t1fx. Coordinator confirmed filing the five IDs in the draft. Paths, launch, keys, scratch capture and CI are marked pending. Reconcile replies before enabling dependent slices. No claims about installed Mac tools or native behavior.

## Standards

Ready. No findings fixed or open. Reviewed against `ef4412100a67f01591d664a8adebcd3f123a2ff4`. Two allowed docs only. `git diff --check` clean, Markdown links resolve. Existing launch and gesture behavior is shown in tables; no new schema, page or state machine implemented.

## Spec

Ready as a draft. No findings fixed or open. Checked the epic against M1–M17 and verified mechanically that each number has a labeled check. M1–M2 cover first paint, M3–M8 host services, M9 tools, M10–M12 input, M13–M15 desktop and M16–M17 CI and installation. Owner decisions remain with the owner.

## Risk

No runtime changes or open review findings. The diff changes no persistent records, API, wire, shared config or synchronization code. Future risks include socket path length and ownership, symlink races, duplicate navigation and bundled identity. M3–M7, M11 and M14 specify refusal or failure checks. Declined to judge native feasibility from the Linux gate. All native trials remain outstanding.

## Proposed tickets

Letters are local blocker references, not ticket IDs. Parent docket-lqi except the dotfiles handoff. Use the named spec checks as acceptance criteria. Each Mac trial needs an owner-arranged session. No new tickets filed here.

| Ref and title | Body | Blockers |
| --- | --- | --- |
| A. Open a real ticket on work_mac | M1–M2. Build both locked variants. Isolate Linux-only imports, omit primary selection and explicitly refuse unavailable watch/protected reads. Run from source with a listed local repo and no hc. Compare List and ticket detail against CLI, then close. No packaging. | docket-lqi.1 |
| B. Share Mac user directories | M3. Resolve config, data, state and private runtime consistently. Read existing CLI approvals and requests after restart; reject unsafe roots. | A, paths answer |
| C. Address one Mac window from the CLI | M4. Claim before bind, bound I/O, test stale and ambiguous peers. Verify state, send and events against two isolated runtimes. | B |
| D. Launch and reopen the installed window | M5. Implement chosen launch route, matching CLI and verified process focus. Race starts, reopen minimized, preserve machine selection, reinstall twice. | C, launch answer |
| E. Reload local changes while idle | M6. Replace the temporary watch failure. Test rename, missing roots, changes during snapshot and overflow. Measure one-second refresh and idle cost. | A |
| F. Read protected content on macOS | M7. Replace temporary refusal with descriptor-based access. Test link swaps and FIFOs; verify allowed files and browser links open in the right app. | A |
| G. Follow the interaction journal across rotation | M8. Verify private files, concurrent writes, rotation and failure isolation through ui events. | C |
| H. Date notes in local time | M8. Check BSD date and timezone rollover through note creation. Fix only demonstrated portability gaps. | A |
| I. Read pull data from a desktop launch | M9. Check Git remote choice and bounded gh results from shell and launcher, including missing tools, auth failure and timeout. | D |
| J. Route live builds and wakes with optional Herdr | M9. Probe hc and app separately. Verify label, routing, one wake and focus. Remove tool access in fixtures and check Local, unknown capacity and saved answers. | D, E |
| K. Use native shortcuts and pasteboard | M10. Apply owner key map to both sessions. Exchange Unicode, preserve drafts, test selection without copy and close/quit. | A, keys answer |
| L. Pan and pinch the Graph | M12. Split pixel and line events, anchor pinch, test limits and natural scrolling both ways without history travel. | A |
| M. Swipe through history | M11. Trace the system gesture first. Verify one travel, cancellation, disabled setting, Graph conflicts and no action replay. | L |
| N. Fit native chrome and typography | M13. Test installed fonts, title, controls and content at both widths including full screen. | A |
| O. Follow system appearance | M13. Remove Omarchy lookup on Mac and compare light and dark content after live changes. | A |
| P. Deliver Notification Center alerts | M14. Use an approved app identity. Test permission denial, suppression, deduplication and actual delivery without hc. | D, E |
| Q. Capture live Retina content | M15. Check ui shot at both scales, exclusive private output and restoration after renderer failure. | C, N |
| R. Capture scratch fixtures without focus changes | M15. Apply the owner procedure, document it for builds and prove no live endpoint, Space switch or focus change on success or failure. | Q, captures answer |
| S. Check the Mac build on PRs | M16. Apply the approved CI plan. Compile both variants and workspace tests, run display-free suites, list hardware exclusions and demonstrate failure propagation. | A, CI answer |
| T. Install the Mac window from dotfiles | M17. Coordinate in dotfiles. Preserve DOCKET_DIR, missing checkout and locked install. Verify twice in a fresh Mac shell and check existing user data. | D, dotfiles coordinator |

## Final gate

`docket check` in main: valid, no errors. The commit hook also listed pre-existing backlog Go warnings. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` ran once on Linux, exit 0. No compiler warnings or failed tests in the log. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (496 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.486s

OK
```

## Round 2

After fetching and fast-forwarding to `b7c4fcc`, commit `a1d7a74` reconciles all five answers in `docs/specs/macos.md`. This section supersedes the draft decisions and slice table above. The owner chose Linux folders, terminal first then a local Docket.app, Command shortcuts, hand-taken screenshots and hosted macOS CI. No answer blockers remain.

Builds never open or capture a Mac window. The owner performs every interactive Mac check, including the first launch. Builds run display-free checks and review evidence supplied by the owner. No Mac access, scratch sessions, windows or implementation in this round. No Try it for a spec.

### Proposed slices

Parent docket-lqi except T in dotfiles. Letters are blocker references, not filed IDs. Apply the linked M checks to each slice.

| Ref and title | Body and acceptance | Blockers |
| --- | --- | --- |
| A. Open a real ticket on work_mac | M1–M2. Build both locked variants. Isolate Linux-only calls and fail closed for unavailable protected reads. Give the owner the terminal command to compare List and ticket detail with CLI without hc, then close. No packaging. | docket-lqi.1 |
| B. Share Mac user directories | M3. Use Linux XDG defaults and a private Darwin runtime fallback. Reuse approvals and requests after restart; reject unsafe roots. | A |
| C. Address one Mac window from the CLI | M4. Claim before bind, bound I/O and test stale and ambiguous peers. Owner verifies state, send and events in isolated runtimes. | B |
| D. Launch Docket.app from the Dock | M5. Install the local bundle and matching CLI. Verify concurrent starts, focus, minimized reopen, session retention and reinstall. | C |
| E. Reload local changes while idle | M6. Replace temporary watch failure. Exercise rename, missing roots, in-flight edits and overflow. Measure one-second refresh and idle cost. | A |
| F. Read protected content | M7. Implement descriptor-relative reads. Test link swaps and FIFOs; owner verifies allowed file and browser launches. | A |
| G. Follow the journal across rotation | M8. Verify permissions, concurrent writers, rotation and failure isolation through ui events. | C |
| H. Date notes in local time | M8. Compare note creation with BSD date across timezone rollover. | A |
| I. Read pulls from a desktop launch | M9. Verify Git remote choice and bounded gh results from shell and Dock, including auth failure, missing tools and timeout. | D |
| J. Route live builds and wakes with optional Herdr | M9. Check hc and app separately. Verify labels, one wake, routing and focus. Simulate absence and check Local, unknown capacity and saved answers. | D, E |
| K. Use Command shortcuts and pasteboard | M10. Test Command-A/C/X/V, brackets, W and Q. Preserve Unicode, drafts and clipboard on selection. | A |
| L. Pan and pinch the Graph | M12. Split pixel and line events, anchor pinch and test limits and both natural scrolling settings without history travel. | A |
| M. Swipe through history | M11. Trace system gesture delivery. Check one travel, cancellation, disabled setting, Graph conflicts and no action replay. | L |
| N. Fit native chrome and typography | M13. Verify system fonts, title and controls at both widths and full screen. | A |
| O. Follow system appearance | M13. Omit Omarchy lookup on Mac. Compare light and dark after live changes. | A |
| P. Deliver Notification Center alerts | M14. Use the installed app identity. Verify permission denial, suppression, deduplication and delivery without hc. | D, E |
| Q. Request native Retina evidence from the owner | M15. Send the coordinator an exact screen, steps, state, appearance, width and agreed destination such as `builds/<ticket>/list-dark.png` with the real ID substituted. Owner takes the window-only screenshot by hand. Inspect original resolution, controls and clipping or record the missing evidence. No build launch or capture. | N |
| R. Render fixtures without a desktop | M15. Use isolated headless GPUI fixtures at 1x and 2x on supported display-free runners. Check dimensions, private exclusive output and restoration after failure. Report unsupported renderers. Never substitute a live window or claim native evidence. | A |
| S. Check the Mac build on PRs | M16. Hosted macOS job builds both variants, compiles workspace tests and runs display-free suites. List exclusions and show failures block the job. | A |
| T. Install the Mac window from dotfiles | M17. Preserve DOCKET_DIR, missing checkout and locked install. Verify two installs, fresh shell and Dock, unchanged user data and CLI-only option. | D, dotfiles coordinator |

### Review and gate

Standards: only the spec changed against `b7c4fcc`; `git diff --check` clean. Spec: verified 17 numbered checks, five distinct decision IDs and no pending marks. Replaced the rejected automated Mac capture plan in M15 and Q/R. Risk: no executable, persistence, wire or config change. Native results remain unverified by design. No open review findings.

`docket check` in main returned valid. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` ran once this round, exit 0. Output included missing evidence and recommendation warnings; no test failed. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (509 tests, 0 expectations)
Ran 10 tests in 0.442s

OK
```
