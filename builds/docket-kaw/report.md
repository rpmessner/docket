# docket-kaw — one terminal, multiple tickets

Branch `fix/docket-kaw-two-ticket-builds`, clean. Commits:
- `3211986c398efcc91bb22dfd30ec264baf29fbd5` supplied ticket
- `0be0c6023034e309734459a2aac75f2506c845bd` implementation, tests and docs

`hc run --bg --label ticket=kawprobe-abc,kawprobe-def` on probe t154 returned the exact value via `hc get`. `hc label` also accepted 4,096 characters, read back at full length. Neither help page specifies a maximum; no ceiling established beyond that. Probe exited 0. No desktop window opened.

Core splits and trims each label, validates ID syntax and uses exact ticket membership for pickup, graph, check and window state. Unknown tickets create no rows. Capacity keeps one entry per terminal, lists its first valid ID and charges each matching repo prefix once, even if not first. README and `docket --skill` document `--label ticket=app-1,app-2`.

## Verification

Before the fix `ready --go --json` returned x-a.1 as stale and unclaimed under `x-a.2,x-a.1`. Afterward the recording hc tests passed:

```
test tests::one_terminal_can_build_multiple_tickets ... ok
test input_tests::wake::two_tickets_one_build ... ok
```

CLI covers one, two, three, whitespace, mixed prefixes and an unknown ID; checks readiness, stale claims, graph, primary ID and counts. GPUI test checks Board alignment, both Go rows building, one build and no wake. `docket check` valid (existing stale Go warning docket-b1n). `scripts/gate.sh` exited 0; tail:

```
text guard ok (333 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.269s

OK
```

Review vs `8a98a5fe6e1fcd6ec9d9ab802d582851862de54d`:

## Standards
Ready. Shared stateless label parsing, no new lifecycle, lint or protected config changes.

## Spec
Ready. All docket surfaces covered. Dispatch launch-line changes belong to the separate skills ticket, not reviewed here.

## Risk
Ready. The CLI and GPUI tests above prove additional IDs do not inflate terminal counts (level 4). Capacity JSON retains one primary per terminal. Repo counts still use prefixes, not checkout identity. Cheapest recheck: `cargo test -p docket-cli --no-default-features --locked --test graph one_terminal`.

Findings: Standards 0, Spec 0, Risk 0.
