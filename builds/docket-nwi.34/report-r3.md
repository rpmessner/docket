# docket-nwi.34: merge round

Merged cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88` into `3c47dce001cd8ef5c6fb9af19ebf332c021fd658`. Git merged cleanly. The incoming retired-claim rules remain intact, and lapse reporting still runs after slot ranking. No product edits were needed during the merge. The worktree is clean; nothing was pushed.

## Evidence

Captured: f8e364126ac4675e58befc9342632ba623d49a88 3c47dce001cd8ef5c6fb9af19ebf332c021fd658

Recaptured all eight pairs and the dark footer extra in `evidence/manifest.json`. Both revisions ran in private headless Sway at 1198 dark and 658 light, with the same made-up Harbor and Kiln data. Harbor shows three unused grants and the recorded refusal. Kiln's footer has zero changed pixels at both widths. No scratch windows remain.

The base CLI reported Harbor as `waiting_for_slot`. The merged CLI reports `stalled` with both lapse counts and the refusal. Both still return `slot_waits: [{"ticket":"harbor-01","job":"new"}]`.

- `cargo test -p docket-cli --no-default-features --locked --test slots`: 69 passed, including the incoming retired-claim tests, the lapse and launch-failure cases, and the `.41` job-kind test.
- `cargo test -p docket-core --lib --locked grants_that_lapsed_since_each_projects_last_start`: 1 passed.
- `cargo test -p docket-window --lib --locked stalled_display`: 7 passed.
- Commit hook `docket check`: `valid: true`, with existing checkout warnings.

## Try it

```sh
python3 /tmp/nwi34.wO9n11/capture.py after /tmp/nwi34.wO9n11/docket-after-r3 1198 dark
python3 /tmp/nwi34.wO9n11/capture.py probe /tmp/nwi34.wO9n11/docket-after-r3 1198 dark | jq '{tickets, slot_waits, project_grant_lapses}'
```

Open `/tmp/nwi34.wO9n11/after-1198-board.png`. Look for one stalled ticket, the Harbor tab mark, and the warning under capacity. Use `658 light` for the narrow capture. No browser preview, database, or walkthrough video applies to this native check.

## Review notes

- Standards: the diff against the new base adds no lint exceptions. The final workspace gate ran Clippy with warnings denied.
- Spec: all approved views were recaptured, and the CLI still exposes the lapse and slot wait independently. The launcher contract entries from `report-r2.md` are unchanged. The skills-side caller remains separate.
- Risk: the incoming retirement release and its journal freshness checks are unchanged. The full collision gate and the retired-claim slot tests both passed. No open Critical or Important findings. No macOS window was tested.

## Final gates

Ran from the main checkout in t6p1. `gates.json` records both commands at the head above, both exit 0.

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.34 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.34: ok
gates feat/docket-nwi.34-lapsed-grants: ok
```

No interactive test sessions were started.
