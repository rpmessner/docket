## Summary

Tickets: docket-zrv
Design: none; nothing a user sees changes beyond fewer 1Password prompts.

1Password asks for the TypeSafe key once, not once per docket command. On Linux, a successful `[jev].key_ref` read is kept in the kernel's per-user keyring for eight hours, so every shell and build run by the same user reuses it.

```text
read key_ref
  cached in @us (named by the reference's digest) and not expired -> use it
  else: one reader asks op (others wait, within the 5 s budget)
        -> set the 8 h expiry, then link into @us
Jev answers 401 or 403 -> invalidate exactly that key; the next action asks op
op fails -> nothing cached; Go is never stopped
no usable keyctl (macOS, or Linux without keyutils) -> kept for the process only
```

The key travels only over pipes: never in the environment, command arguments, files or output. Reads don't renew the expiry.

**Not covered (asked as docket-q-41081724ab531130):** this keyring isn't cleared by locking the screen, and can outlive logging out while Herdr or systemd processes keep running. Clearing on lock and logout would be a follow-up built on this.

## Evidence

- **Before:** a second docket command called `op` again. A 401 didn't evict the old key. A late rejection removed the replacement key (`keyctl unlink` matches by name; now `keyctl invalidate` on the exact serial).
  **After:** all three tests pass. 16 CLI and 13 core Jev tests pass, the Linux ones against a real disposable kernel keyring. No payload was put in the real `@us`.
- Probe: `keyctl id @us` is unchanged after joining a new anonymous session keyring, which shows it's per user, not per login.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 7ef37491 on base 793ad202.
- Not verified: a live 1Password or TypeSafe call, a full eight-hour run, or native macOS.

## Try it

With keyutils installed and `[jev].key_ref` set: unlock 1Password, run `docket check` in one shell and `docket go` in another. 1Password should ask once.

## Merge Danger

**Door:** two-way

Reverting goes back to one prompt per command. A cached entry expires on its own within eight hours.

**Blast Radius:** secrets

Every process running as the same user can read the cached key for up to eight hours, builds included. That's the scope the owner picked.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
