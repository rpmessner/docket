# docket-dnc.30.3 — Round 2

Normal merge `22e32ff9fef941af860eee1c40d60d86db9a6435` on `feat/docket-dnc.30.3-wake-ups`. Parents `81cb7688a69f8867678da126732849cc32ff1cb3` and `fb7e11aed9ea7e75f12fd68072184e04c9873d82` (origin/main). Clean checkout, no push. The .30.9 ticket closure relative to origin/main is inherited unchanged from the assigned base `2c39fa6`.

Resolved `model.rs` with both the notification settings and independent ready-go snapshot. Removed the global-only wake lookup. Queue and pull outcomes use `Model::coordinator(root)` from main. Desktop alert seen policy and pull cache remain intact.

Updated the headless epic and pull tests to load real scratch TOML with global `t11` and an alpha checkout override `t99`. Both failed before routing changed and passed afterward. Recording hc saw the inherited queue batch and both merged and closed notices at `t99`. The global fallback and no-coordinator queue tests also passed. No GUI windows opened this round; verified the only docket client was PID 3076063 on `/run/user/1000`, not our scratch runtime.

`scripts/gate.sh` exit 0 including desktop-alert and wake tests. `git diff --cached --check`, commit hook and `docket check` passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (189 tests, 0 expectations)
Ran 9 tests in 0.326s
OK
```
