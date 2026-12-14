# docket-4bo.10 — read-only machine switch

Branch `feat/docket-4bo.10-machine-switch`, clean at `c4e579db426c18793e92e092b90fec23c49b76e4`. No push, PR, install or ticket close. Owner trial outstanding.

- `01745bd`: v1 `docket remote snapshot --json`, shared typed overview, bounded Herdr adapter, scratch CLI and recording-client tests.
- `98cb4b0`: real window switch and `ui --machine NAME`, link table and workers, per-identity views, control guard, rendered tests and `docs/specs/remote.md`.
- `17b0470`, `11ddd8c`: merged integration through `313b022` then `e270ec8`. The first attempt at the newer tip stopped on the coordinator's ticket copies. The coordinator cleared them before the second merge. No ticket edits in the branch diff against `e270ec8`.
- `c4e579d`: measured shortcuts and overflow, partial counts, machine tags and stricter transport and rendering checks.

## Try it

1. After publication, on `work_mac` check out a revision containing this work. From its root run `cargo install --locked --path crates/docket-cli --no-default-features --force`. Update the **docket executable on Herdr's PATH** if that installation directory isn't first. No far window, Herdr update or service is required. Keep `repos` and optional `watch` in that machine's docket config; confirm `gh` can read the projects there. Check `printf '%s\n' '{"v":1,"read":"overview","lookup":[]}' | docket remote snapshot --json`: expect `v:1`, `config:"ok"` and the far projects. The binary version alone doesn't establish protocol compatibility.
2. Here, use the coordinator's updated window build with default features. A fresh `docket ui` opens on Local. At the far left click `work_mac`. Expect Reading, then a read-only view showing its name and count. Use the project picker or a shortcut. Switch back and forth: Local retains its own view; the far side remembers its project and tab. `N+` is a lower bound and `?` means the total is unknown.
3. Read Questions, then Pull requests. Compare a shared URL with Local: look for `GitHub · #number`, the machine and project, and the approval destination. No remote Approve or Add. Choose a project before Go. An empty list distinguishes no Go decisions from no approved work and points to Questions.
4. Interrupt only the network link to `work_mac`. Expect Not connected, elapsed time, Retry and the last snapshot with age when the identity is still known. Retry while disconnected must not submit anything. Restore the link and press Retry; expect fresh rows and Connected. Leave Local open for a refresh interval and check the far count again. With an older CLI expect Update docket, not an empty list.

Native GPUI, not a registered web preview. Unit, preview owner, URL, database, browser seed, walkthrough JSON, recording and video: not applicable. No desktop scratch window or terminal was started. The one docket client on the normal runtime was left untouched. No operation ran on the real far machine.

## Evidence

- CLI test failed first with unknown command `remote`, then passed against an isolated Git checkout with a space in its name. It checks version refusal, missing config, successful and failed sections, unchanged ticket bytes and rejection of `remote act`. Headless run: `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-cli --no-default-features --locked --test remote`.
- Link test was written before implementation (first run failed to compile on missing table symbols, not an assertion failure). It enumerates 30 state/event pairs and checks installation, invalidation and coalescing. The state-machine skeleton keeps I/O outside `step`. Separate tests cover identity rename/replacement, late replies and transport failures.
- `input_tests::machines::machine_switch` drove GPUI at 658 and 1198. The final 20 PNGs are in `/tmp/docket-4bo10-final/`: `{658,1198}-{before,local,questions,picker,pulls,go,stale,offline,missing,old}.png`. Contact sheet `/tmp/4bo10-review.png`. Before images were taken prior to wiring the switch. To regenerate after images, set `DOCKET_MACHINE_SHOTS` to a fresh empty directory and run `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-window --lib --locked machine_switch`. Captures use made-up data, not the owner's window.
- `docket check`: valid, no errors. `git diff --check e270ec8...HEAD`: clean. Parsed all six JSON examples in the spec.

## Standards

Reviewed in this session from `d4e1825e33e91642ae15e5ae85ddd975006d86c1`. Fixed long rendering functions and untyped JSON. The first gate flagged a GitHub fixture in `machines/fixtures.rs`; moved this test-only module to the repo's `machines/tests.rs` convention. No protected files, exemptions or lint changes. No open blocking findings.

## Spec

Fixed a narrow top-bar regression that hid a waiting project and a GitHub label that changed the selectable title. Both existing regression tests now pass. Added far shortcuts, machine-tagged control state/events and partial tallies. No remote controls for decisions; R8's draft and pending-send behavior needs the later action slice. The v1 read covers the picker, question cards, Go, pulls and step counts, not the future full-parity tables. The overview rejects oversized responses rather than implementing cursor paging. Detail reads, receipt lookups, remote notices and writes remain outside this slice.

## Risk

The safety fact is that the only machine exec adapter constructs one fixed command and fixed overview stdin. `herdr::tests::far_client_has_only_the_snapshot_verb` ran that adapter against a recording fake and passed. Remote `ui send` is refused; the rendered test checks the local question stayed open. `replacement_cannot_inherit_a_session_or_install_an_old_reply` and `only_complete_compatible_replies_install` passed. Snapshots stay in memory. Preferences contain only view history and pins keyed by core ID/session. A failed section retains its previous rows with age. Live Herdr error wording and real timing remain for the owner: only a definite child missing-command diagnostic or incompatible reply gets Install/Update; an ambiguous transport failure stays Stale or Not connected. No real disconnect, live GitHub or far installation was tested.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** after both integration merges and fixes. Full output `/tmp/docket-4bo10-gate-final.log`. Includes `repository_tickets_round_trip ... ok`, `295 passed; 0 failed` in docket-window, `advisories ok, bans ok, licenses ok, sources ok`, `lint floor ok (68 entries, 6 crates)`, platform boundary OK, `text guard ok (488 tests, 0 expectations)`, `Ran 10 tests ... OK`.

## Round 2

`597100e` on the same branch. Integration tip `e270ec8` was already merged. This round changes only `crates/docket-window/src/`; the snapshot, link table, protocol and read-only boundary did not change.

- Local and far now share the underlined decision tabs and circular counts, the project label and badges, question frame, title, recommendation and evidence hierarchy, pull row frame, title and metadata styling, and Go section headings. Project controls sit at the right. The far cards have plain references and “Read only in this slice” instead of actions. No duplicate machine/project heading above a single project's cards.
- The connected line says `work_mac · read 3s ago`. The offline fixture shows `Not connected to work_mac for 12s. Showing what was read 1 min ago.` Both sides use the same seconds/minutes formatter. Retry is still available. The two empty Go explanations are unchanged.
- **Why Local showed 3+:** the first capture had one waiting question and two Go decisions but no successful GitHub listing. The tally appends `+` only when at least one input is unknown and the known sum is positive. On Local this can be an unreadable question or step store, or a pull listing without rows. Zero known with incomplete inputs shows `?`, not zero. Round 2 supplies successful empty pull listings from the scratch stub and asserts `Local 3` (exact). No unknown source was converted to zero to make the capture look complete.

**Evidence:** 18 fresh PNGs at `/tmp/docket-4bo10-round2-final/{658,1198}-{local,questions,picker,pulls,go,offline,stale,missing,old}.png`. Inspected both contact sheets: `/tmp/4bo10-r2-final-sm.png` and `/tmp/4bo10-r2-wide.png`. The updated rendered test first failed on the missing read-only line. It now checks badge bounds inside the tabs and shortcut, picker alignment, the exact Local count, card contents, absent actions, Go headings and both explanations, age and recovery wording at both widths. The full `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**; 295 window tests passed, 0 failed. Log: `/tmp/docket-4bo10-round2-gate.log`. `docket check` valid; diff whitespace clean. No scratch terminals or desktop windows, no real far access. Use the same Try it steps above; no further far CLI changes for round 2.
