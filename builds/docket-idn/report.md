# docket-idn — repo request status

Branch `feat/docket-idn-repo-status`, base `a3e2d8af25a001f46db454d188ec558191f7f784`. Clean worktree. No push or PR.

- `c12d67d` supplied ticket
- `aa1ce1c` CLI, read-only lookup and persistent withdrawal
- `72b79e5` pending requests in window state
- `13dd1e2` README, spec and `--skill`

## Before and after

Before: piped request printed `"Requested"`; status failed with `unknown command 'status'`. The window test saw `Null` instead of a requests array.

After, scratch PTY (`SHELL=/bin/sh`):

```text
Requested
The owner sees 'Review idn-probe' in the docket window's repo row. Check with docket repo status.
```

`repo request --json`:

```json
{"status":"Requested","next":"The owner sees 'Review idn-probe' in the docket window's repo row. Check with docket repo status."}
```

`repo status --json` returned `{"status":"Requested"}` in `/tmp/idn-probe`, `{"status":"none"}` in `/tmp/idn-other` with the same scratch data. The record's inode, size and mtime stayed unchanged. After withdrawal: `{"status":"Withdrawn"}`. Re-request succeeded. CLI integration also verifies `{"status":"Declined","next":"The owner can still add this repo by hand."}` and `{"status":"Added"}` after manual config, without changing the record. Verified `--skill` onboarding output.

## Verification

- Red then green: `cargo test -p docket-cli --no-default-features --locked --test onboarding` and `cargo test --locked -p docket-window onboarding`. The headless window test checks alpha's path, prefix test, two tickets, requester and Requested state, then an empty list after withdrawal and beta's Add. No desktop window launched or captured. No live socket probe.
- `docket check`: valid, pre-existing stale Go warning for docket-b1n. Hooks passed. `git diff --check` clean.
- `scripts/gate.sh` exited 0 (`/tmp/idn-gate7.log`). Scratch XDG config/data, `MISE_AUTO_INSTALL=false`, `SHELL=/bin/sh`. Earlier attempts triggered unrelated mise tool installs (interrupted), flagged lint issues (fixed), and failed the existing Herdr liveness test with scratch runtime. Final gate used unchanged Herdr runtime. Scratch CLI probes used isolated config, data and runtime.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (390 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.271s

OK
```

## Standards

No findings. Existing FSM and atomic update path handle withdrawal. No lint, guard or tab view changes.

## Spec

No findings. Config wins, stale Added alone is none, and only the loaded model's pending reviews appear. No new way to add a repo.

## Risk

No blocking findings. Status bypasses ticket loading, uses read-only config and record readers, suppresses parser details and emits only this checkout's status and optional guidance. Old windows deserialize with an empty requests list; use a rebuilt window for confirmation. Request JSON deliberately changes from a string to an object. Withdrawals previously deleted cannot be reconstructed.
