# docket-dnc.37.27 — Go wording

Commit `c9cf23a0296e641a9cfc78c385b12b0b64b73f57` on `fix/docket-dnc.37.27-inherited-go-wording`. No push or PR. Ready for coordinator integration.

The reader chose its button from `own_go()` while other surfaces showed effective approval. `go::wording` now matches core's resolved decision once per presentation. Core and permissions are unchanged. A direct grant survives clearing the epic (`Ticket::set_go`, `Repository::edit_go`, spec decisions on inheritance and 36). **Keep Go if the epic loses it** therefore remains available beside the inherited status, not in the title bar.

## Wording

Each cell is before → after. “None” means no Go badge. E is the nearest marked epic ID.

| View | Direct | Inherited | Undecided |
| --- | --- | --- | --- |
| Detail | Go · clear → Go + Remove go | Go via E + Mark go → Go via E + Keep Go if the epic loses it | Mark go → Mark go |
| Board card | Go → Go | Go → Go via E | None → None |
| Graph node | Go → Go | Go → Go via E | None → None |
| List row | None → Go | None → Go via E | None → None |
| Timeline row | Go → Go | Go → Go via E | None → None |
| Go tab | Pickup/stall context only → adds Go; inline Marked go + Undo → Go + Undo | Pickup/stall context only → adds Go via E | Mark go + Backlog → unchanged |

Go tab membership, Mark all go, undo receipts, Graph summary counts and readiness are unchanged. Closed and parked tickets still have no reader action.

## Evidence

Headless GPUI, synthetic `alpha` repo, `test-1.1` under `test-1`. Reproduced Mark go with inherited status before changes. The new test failed on the old Graph, then passed for all three states in both Graph and reader at both widths. It clicks the secondary action, clears the epic in the fixture and confirms the child remains its own source. Re-marking the epic and clicking Remove go restores inherited status without Mark go.

- 658: [before](before/watch-inherited-658.png) / [after](after/watch-inherited-658.png)
- 1198: [before](before/watch-inherited-1198.png) / [after](after/watch-inherited-1198.png)
- `cargo test -p docket-window --locked --lib go_`: 15 passed. Focused Clippy passed after borrowing the presentation and restricting helper visibility.
- `docket check` in main: valid, no errors. Existing stale marks on closed docket-b1n and docket-dnc.42 left untouched.
- No scratch terminals or desktop windows opened. Hyprland PID check found only the regular runtime. Three pre-existing untracked tickets (.25/.26/.27) left alone.

## Standards

Reviewed `5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a...c9cf23a`. Ready. Pure presentation over core's decision, existing navigation events and effects, no new state machine or lint exceptions. No open findings.

## Spec

Ready. The rendered assertions check both presence and absence of labels and buttons, including after direct removal. The old direct control actually read Go · clear; the requested Remove go now accompanies a separate Go label. No open findings.

## Risk

Ready. No changes to persistence, wire formats, public APIs, shared config or concurrency. The actual scratch write/read test verifies grant semantics; the Graph motion and history tests passed. Very long IDs can truncate in compact cards; full source is in the reader. No critical or important findings. Desktop deployment and sibling branch integration are outside this build.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. [Full output](gate.log).

```text
test result: ok. 270 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.27s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (456 tests, 0 expectations)
Ran 10 tests in 0.321s

OK
```

## Try it

After coordinator install, open Graph and select an unmarked child of a marked epic. Match **Go via <epic ID>** on the node and reader. The reader offers **Keep Go if the epic loses it** below the title. On scratch data only, click it to see **Go** and **Remove go**. Remove the direct mark and the epic label returns. An undecided ticket alone offers **Mark go**.

To replay without touching live data, from the build checkout:

```sh
shots=$(mktemp -d)
nice -n 19 env DOCKET_WATCH_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked --lib go_wording_on_graph_and_reader
ls "$shots"
```

The test seeds temporary repositories. Native GPUI; no browser preview, unit, URL, database, walkthrough JSON or video. Coordinator owns publication and closure.
