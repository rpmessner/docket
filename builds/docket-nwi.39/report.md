# docket-nwi.39: Hold on a parked project

Committed as `ab960327c3872bf0d6d0dcb63e1e2a7ef48f512e` on `feat/docket-nwi.39-parked-hold`, based on `ebdd0daba673438d93aeee15b92ad090c3724963`. The worktree is clean. Nothing was pushed or merged.

`docket hold ID --reason TEXT --waits-on 'parked-repo:/absolute/main/checkout'` requires the exact main checkout key from `docket coordinator --json` and refuses projects that are not parked. The hold-kind table treats this as a coordinator wait, with no owner step, recheck or one-hour expiry. Unparking does not alter the hold. The normal release and ticket/Go lifecycle rules still apply. CLI help and the README document the command. The window did not change.

## JSON contract for Skills

`docket hold --list --json` still returns a map keyed by ticket ID. A returned project has this row (existing optional fields may also appear, such as `other_open_ask`):

```json
{
  "app-1": {
    "reason": "Wait for the library project to return",
    "waits_on": "parked-repo:/absolute/main/checkout",
    "by": "t42",
    "at": "2026-12-21T18:00:00Z",
    "approved_at": "2026-12-21T17:00:00Z",
    "owner": "coordinator",
    "parked_repo": "/absolute/main/checkout",
    "ready_to_resume": true
  }
}
```

`docket stalled --json` adds this top-level map when it has parked-project holds in scope:

```json
{
  "parked_holds": {
    "app-1": {
      "waits_on": "parked-repo:/absolute/main/checkout",
      "parked_repo": "/absolute/main/checkout",
      "ready_to_resume": true
    }
  }
}
```

Read `parked_holds[ID].parked_repo` and require `parked_holds[ID].ready_to_resume === true` for the resume signal. The hold-list equivalents are `[ID].parked_repo` and `[ID].ready_to_resume`. Both omit `ready_to_resume` if the project is parked, if Herdr cannot be read, or if the checkout disappears or is removed from the config. A successful read can confirm an unpark even if no coordinator is running for that project. `parked_holds` is omitted when empty. A confirmed return makes `board` report `work`; the ticket can still be `held`. Keep handling `other_open_ask` as a duplicate diagnostic. The signal does not release the hold or authorize dispatch. `ready --go --json` exposes the typed target in `hold.waits_on` as usual, without a resume signal.

## Evidence

- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test stalled`: 33 passed. The new CLI tests exercised both refusals, persistence and an empty owner step list, a hold aged beyond one hour, board `empty` to `work` on return, unchanged hold bytes until explicit release, failed reads and missing checkouts, and a second ask in both duplicate diagnostics.
- The new admission tests failed first on the generic `expected a valid wait target`, and the resume tests failed on missing JSON fields. Removing the successful-read requirement made the inconclusive-read test fail with `true` where no signal was expected. Age and duplicate coverage passed as soon as the new kind was admitted, using the unchanged accounting rules.
- Warnings-as-errors CLI Clippy passed: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 CARGO_BUILD_WARNINGS=deny cargo clippy -p docket-cli --no-default-features --all-targets --locked`.
- `docket check` in the ticket checkout reported `valid: true` and no errors, with existing ticket warnings.

## Review notes

- **Standards: Ready.** The new kind is declared in the exhaustive hold table. The CLI shares one read-only projection for list and board JSON. Fixed pre-gate lint findings by moving write-target validation out of the hold writer and using typed fixtures and the existing file-write style. No protected files or suppressions changed.
- **Spec: Ready.** All CLI scenarios in the ticket are covered. The signal is not linked to hold removal, asks still take precedence in accounting, and the window and Skills code are unchanged as requested. No visual check applies.
- **Risk: Ready.** The CLI tests show that a confirmed return does not change the record and that incomplete reads fail closed. New JSON fields are additive and no derived fields are stored. Older Docket readers cannot parse the new wait target, so upgrade readers before creating these holds. Mixed-version rollout and the downstream Skills consumer were outside this build.

## Final gate

Ran the sole listed command from the main checkout in Herdr terminal `t5tg`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.39 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. Output: `check_gate docket-nwi.39: ok` and `gates feat/docket-nwi.39-parked-hold: ok`. `builds/docket-nwi.39/gates.json` records that exact gate at `ab960327c3872bf0d6d0dcb63e1e2a7ef48f512e`.

No child agents or previews were started. The command-only terminals (`t5sv`, `t5t7`, `t5tb`, `t5td`, `t5tf`, `t5tg`) have exited. Publication and the downstream Skills work remain with the coordinator.
