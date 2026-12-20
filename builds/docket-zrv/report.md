# docket-zrv report

Complete at `7ef37491c1c4a0dbe1abaac1d53994f7a1113b71`, based on integration tip `793ad20291e89ba9098e58b966c2a83f140f1ef5`. Nothing pushed or opened.

## What changed

- Linux shares a successful Jev `key_ref` read through `keyctl` and the kernel's per-UID `@us` keyring. The entry expires after eight hours; reads do not renew it. Concurrent misses for the same reference wait for the first reader within the existing five-second budget.
- Only the reference digest names the entry. Docket sends the key over pipes, not through the environment, command arguments, files or user-visible output. It sets the expiry before linking the entry into `@us`.
- A failed `op` read is never cached. Jev's HTTP 401 or 403 invalidates the rejected key so the next action asks `op` again. Other failures do not evict it or stop Go. macOS and Linux without usable keyring access keep successful reads only for the process. `key_file`, scoring and records are unchanged.
- `docs/platform.md` records the keyutils requirement and the distinction between a per-user keyring and a login session.

## Suggested ticket check

On Linux with keyutils installed and an opted-in `[jev].key_ref`, unlock 1Password and run `docket check` and `docket go` across shells and builds as the same user. Within the eight-hour window, the first command that needs the key asks 1Password and later commands reuse it. The first command that needs the key after expiry asks again. Locking the screen does not clear the entry, and logout may not clear it if same-user processes are still running. Never print the key to check it.

## Evidence

- `keyctl id @us` returned the same ID before and after joining a new anonymous `@s`. No payload went into the real `@us` during the probe or tests.
- Red tests failed because the second command called `op` again, because a 401 did not evict the old entry, and because a late rejection via `keyctl unlink` removed the replacement. Each passed after its corresponding change.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo test -p docket-cli -p docket-core --no-default-features --locked --test jev`: 16 CLI and 13 core tests passed at final source. The Linux CLI tests used a real disposable kernel keyring and fake `op` and `curl`. They covered distinct sessions and repos, concurrent reads, the configured 28,800 s TTL and real kernel expiry compressed to one second, locked `op`, rejection and replacement, and redaction of the key from command output and the keyring description. The `keyctl` fixture also refuses the test key on argv or in env.
- The installed curl on loopback returned exit 22 and no stdout for 401, 403 and 503. Its private stderr contained only the HTTP status with the configured write-out.
- `docket check` in the main checkout with a registry-only scratch config returned `valid: true`, no errors, and existing unrelated warnings. No production Jev settings were loaded for that check.

## Review notes

- **Standards:** No open findings. Linux commands and the shared cache stay behind `docket-platform`; digest computation uses the existing hash helper. No new Cargo dependency, lint exception, or cache files. Fixed the initial Clippy findings before the final gate.
- **Spec:** No open findings for the confirmed per-user scope. The expiry check is fixed from the first successful read, not from last use. Screen-lock and guaranteed logout clearing are outside this round.
- **Risk:** Fixed a kernel race found during review. `keyctl unlink` can remove a new key with the same description even when given the old serial. `keyctl invalidate` acts on the exact rejected key. The CLI regression pins the old key, replaces it during the request, returns a 401, and scores with the replacement without a new `op` call. No open Critical or Important findings.
- **Not verified:** No live 1Password or TypeSafe call, eight-hour wall-clock run, or native macOS run. Linux fallback without usable `keyctl` was exercised by the existing CLI fixtures.

## Commits and final gate

- `d9a482a3` feat(docket-zrv): cache the Jev key in the Linux user keyring
- `7ef37491` fix(docket-zrv): invalidate only the rejected Jev key

From `~/dev/utils/docket`, the single listed gate was run and recorded for the final commit in `builds/docket-zrv/gates.json`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-zrv --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-zrv: ok
gates feat/docket-zrv-keyring: ok
```

The initial gate (`t3bb`) was stopped before fixing the stale-rejection race. The final gate (`t3bn`) exited 0. No agent sessions or previews were started. Scratch command terminals for retirement: `t39p`, `t39s`, `t39t`, `t39v`, `t39x`, `t3b1`, `t3b3`, `t3b7`, `t3b9`, `t3bb`, `t3bg`, `t3bk`, `t3bm`, `t3bn`.
