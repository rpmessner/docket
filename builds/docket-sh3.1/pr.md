## Summary

Tickets: docket-sh3.1
Design: None: nothing a user sees changes.

The first step of the rule 1 spec (docket-sh3): scripts that prepare a separate `agent` Linux user on the desktop so builds can later run as it. Nothing changes on a machine until the owner runs setup with sudo.

```text
scripts/
├── agent-user-check    # no sudo: reports Today / Dual / Separated
├── agent-user-setup    # dry run by default; --apply needs root; idempotent; writes a manifest
├── agent-user-undo     # removes only what the manifest says setup created
├── agent_user.py       # shared engine
└── test_agent_user.py  # 32 tests, run by gate.sh
```

- Creates a system user `agent` (own home, locked password, toolchains under its home) and a group `docket-agent` holding only the owner and agent. It refuses to add agent to any privileged group (wheel, input, tss, video, docker and others).
- Shared checkouts live in `/srv/docket-work`, outside both homes.
- Owner records outside Git (`~/.local/share/docket`, `~/.config/docket`) become owner-only (0700, no ACLs).
- The owner, paths and group come from arguments or are read at run time; no names or home paths are written in the repo.

| State | Meaning |
|---|---|
| Today | user, group or shared directory missing, or an owner record isn't owner-only |
| Dual | all of that ready, but agent sessions still run as the owner |
| Separated | agent sessions and Herdr run only as agent |

## Evidence

- Red then green for each state (Today, Dual, Separated, and a writable parent of an owner record falling back to Today), plus 8 setup and 8 undo tests against temporary directories with real `setfacl` and `getfacl`.
- On the desktop, read-only: `agent-user-check` reports Today and lists the owner records that aren't owner-only yet; `agent-user-setup` without `--apply` printed its plan and changed nothing; `--apply` without root was refused.
- No personal names, host names or home paths in the new files.
- Full gate recorded with closeout at af4aba0c.

Not verified: a real `--apply` and undo (they need sudo; that's the owner's step after this merges).

Known gap, filed separately: records inside the repo's `.git/docket` (Go marks, holds, questions, approvals) are inside `.git`, which agents must be able to write. An agent could replace that folder, so those records must move out of `.git` before agents run as the agent user (docket-sh3.7).

## Merge Danger

**Door:** two-way

**Blast Radius:** none until run

New scripts only. Running setup is the owner's choice, and undo removes what setup created.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
