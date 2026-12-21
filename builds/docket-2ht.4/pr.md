## Summary

Tickets: docket-2ht.4

Design: None: terminal prompts only; nothing in the window changes.

Automatic updates are opt-in per machine. The owner enrolls a machine once at a terminal; an existing regular install switches to a managed one only at its first verified update.

```text
scripts/bootstrap
  --enroll   ask the local owner at a terminal; record a private, versioned grant
  --check    nonzero with "Automatic updates not enabled" without a grant
  --revoke   invalidate the worker, even if the owner re-enrolls right away
  --remove   preview, ask, revoke, then remove only unchanged recorded outputs

updater (before fetching, and again under its own lock at activation)
  no valid grant -> stop
  first verified activation
    install matches the reviewed CLI / Mac bundle and signature -> switch to managed, keep the original pair for rollback
    otherwise -> report "Unmanaged install at PATH", change nothing
```

## Evidence

- **Before:** no enrollment; nothing stops an updater on a machine the owner never agreed to.
- **After:** scratch terminals cover refusal, no consent despite pairing and install, a one-time grant, revoke and re-enroll. The CLI fixture covers cancellation during verification, just before the swap and at Ready, migration, rollback, collisions, failed builds and removal.
- Review fixed two reproduced gaps: a changed Ready receipt still activated, and an added empty directory was deleted. Receipt hashes and directory modes are now verified.
- `scripts/gate.sh` passed at d02dbfca (run by the coordinator alone after the reboot).
- **Not verified:** a real paired install on work_mac; the owner tries that later in a throwaway home.

## Merge Danger

**Door:** two-way

**Blast Radius:** installs

No OS job is installed yet (that is docket-2ht.3). Existing installs stay untouched until a verified update with a grant.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
