# docket-nwi.67: Grant notice history

## Command and report

```sh
docket slot notice <grant-id> --result <result> --json
docket capacity report --since 2026-12-20T12:00:00Z --until 2026-12-20T12:15:00Z --by-project --json
```

`--json` is optional for `slot notice`. Use the `id` from the grant. Results are `delivered`, `refused`, `failed`, `not-routed`, `uncertain`, `read`, `launch-attempted`, and `launch-refused`. `delivered` means the route accepted the notice, not that a human read it. `read` means a coordinator's capacity read returned that grant. Docket records its own timestamp and returns `{grant_id, result, at}`. An unknown grant or result exits 2 without appending. A known grant remains recordable after expiry or redemption. The verb works outside a checkout and does not rank, redeem, release, or regrant.

Journal JSON example:

```json
{"at":"2026-12-20T12:00:00Z","event":"collision","project":"","ticket":"","job":"new","grant_id":42,"grant_notice":"delivered"}
```

`grant_notice` identifies the observation. The existing `collision` event value lets older readers count the line without changing slot state or shifting position-based grant IDs. Blank `ticket` and `project` leave older readers' collision holds alone. The replay checkpoint version changed so a checkpoint written by an older reader cannot hide a notice.

`capacity report --json` adds `grant_notices` only when there are matching observations. Each entry has `grant_id`, `project`, `ticket`, `job`, `granted_at`, and `events` (`{at, result}` in append order). The bounds apply to `events[].at`: `--since` is inclusive and `--until` is exclusive. A grant can predate the window. The fixture shows `[delivered, read]` on the redeemed grant and `[delivered]` on the unread grant that lapsed. Existing metrics, `--by-project` totals, and plain-text output are unchanged.

## Verification

- Red first: the two CLI verb tests hit `unknown command 'notice'`; the replay test lost `Delivered` when the checkpoint version was held at 1; the bounded report test failed on missing `grant_notices`. Logs: `/var/tmp/docket-nwi.67-red1.log`, `/var/tmp/docket-nwi.67-red2.log`, `/var/tmp/docket-nwi.67-red-cache.log`, and `/var/tmp/docket-nwi.67-red-window.log`.
- Green after merging main: 124 CLI slot tests, including the design-round replacements from #645; 5 history replay tests and 8 report tests. `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` passed 5 exhaustive models with unchanged counts and 4 CLI lock tests. The bounded report fixture passed again with the final idle-time assertion.
- An old installed Docket and the built CLI read the same scratch journal after two new notice events. The old JSON stayed unchanged, the new JSON differed only by `grant_notices`, and their plain-text reports matched. `docket check` in the main checkout returned `valid: true` with no errors.

## Review notes

- Standards: no open findings. Removed untyped JSON from tests and kept the notice verb out of the slot lifecycle.
- Spec: no open findings. The report retains #640's filters and totals, and the slot tests cover #645's replacement behavior. Route instrumentation belongs to sk-xr6.121 and was not exercised here.
- Risk: no open findings. The existing machine lock serializes the append. The real CLI replay and old-checkpoint regression cover the journal format and its fallback. Live notice delivery and a browser were outside this build.

## Final gate

- Commits: `f52c1e2a` (verb and journal), `6db797f9` (merge main at `43983ed5`), `9c0a8392` (report).
- Passing HEAD: `9c0a839221769dc4bd460cec8b90d02958c5d783`. Receipt: `~/dev/utils/docket/builds/docket-nwi.67/gates.json`.
- Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
- Ran from `~/dev/utils/docket`: `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.67 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Gate terminal `t9zp` exited 0: `gates feat/docket-nwi.67-grant-notices: ok`. Total 1508 s including slot wait. The worktree is clean. No scratch windows or test agents were started.
