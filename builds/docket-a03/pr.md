## Summary

Tickets: docket-a03
Design: None: nothing a user sees changes.

Today a project whose default branch is production and whose work branch is another branch (for example staging) can't tell docket that until a docket.toml reaches production. Until then docket treats production as the work branch. This adds an owner-only local registration:

```text
docket work-branch staging --owner      stored in <git common dir>/docket/work-branch, shared by every worktree, never committed
docket work-branch --clear --owner
```

`docket branch` for an unlinked project:

| docket.toml `work_branch` on origin/<default> | Registration | Result |
| --- | --- | --- |
| absent | absent | default branch (unchanged) |
| set | absent | that branch (unchanged) |
| absent | R | R |
| equals R | R | R |
| differs from R, including the default branch | R | refused, naming both |

The resolution fails closed: an unreadable registration, or a registered branch missing from origin, is refused and never falls back to the default branch. Linked projects ignore the registration, and `docket work-branch` refuses on them.

A local registration was chosen over reading docket.toml from a named branch. A docket.toml read from the work branch could be edited by a merged build pull request to point docket at production. The registration is an owner command, in a file the guards already protect.

## Evidence

- Five new CLI tests (`crates/docket-cli/tests/commands.py`) failed against the old code (6 failures) and pass now. They cover: a production-style default branch without docket.toml; `--owner` required; the same answer from the main checkout, a worktree and a subfolder; fail closed after the registered branch is deleted on origin; clear; bad and unknown names; the agree/conflict table; unreadable stores; linked projects.
- End to end against the skills' real `sync-main.py` in a scratch clone (default `production` without docket.toml, `staging` with it). After registration the build base and pull request target are `staging`. After `staging` is deleted on origin, both docket and sync-main refuse.
- The guards protect the new file with no hook change. With this binary, a file-tool write to `.git/docket/work-branch` and an `echo main > .git/docket/work-branch` are both refused.
- The full gate is recorded with closeout at 63314e67.

## Merge Danger

**Door:** two-way

**Blast Radius:** work-branch resolution

`docket branch` feeds build bases and pull request targets, so a wrong answer would aim builds at the wrong branch. Projects with no registration resolve exactly as before. The guard inventory gains `docket/work-branch` and the `work-branch` owner command. The pinned test is updated. The coordinator's guard review: the hook unions the live inventory with its built-in minimum, and the key set is unchanged. The hook's offline fallback list gets the new entries separately (dotfiles).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
