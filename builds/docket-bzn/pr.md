## Summary

Tickets: docket-bzn
Design: None: nothing a user sees changes.

docket decides merges by project type. A project you mark `personal` or `prototyping` can merge without your Approve when that type's conditions hold at the pinned head. Production projects, including any project with no type set, answer exactly as today.

```text
merge_verdict(pull at head H)
  exact owner Approve, or carried approval                → owner_approved / approval_carried  (unchanged)
  project type from your registry (missing → production)
    personal | prototyping, and the merge-types table (skills origin/HEAD) holds:
      gate recorded at H in the stage log
      review recorded at H, or carried across a clean tip merge
      no protected path touched (either side of a rename)
      Merge Danger door is two-way
      pull metadata readable and unchanged while paging files
                                                          → type_personal / type_prototyping
  open blockers, records only, linked rules               (unchanged)
```

```diff
 docket pull show --json            (six keys, version 1)
+  reason: "type_personal" | "type_prototyping", approved: true, approved_at: null
 docket guard paths --json
+  projects:       "<config dir>/projects.toml"
+  projects_local: "<config dir>/projects.local.toml"
```

## Evidence

- **Verdict:** 9 pure verdict cases, one per row of the merge-types table plus the head-moved case.
- **CLI:** 37 receipt tests against fake GitHub, including:
  - production JSON unchanged byte for byte;
  - both typed reasons;
  - a push, and a push during file pagination, read not approved;
  - protected paths and renames;
  - a one-way door;
  - evidence from the records branch;
  - a carried review with a fresh gate.
- **Guard paths:** 2 tests, including `XDG_CONFIG_HOME` and `DOCKET_CONFIG_DIR`.
- **verify-merge:** passes, run as a gate step.
- **Conflict round:** merged the work branch (7a8bc2ed, then fd7d5635). Three files conflicted (pull show help, pull preflight, receipt store); release-target refusal still runs before any typed or records-only allowance, and a linked typed pull now gets a live base check (new test: `type_personal`, or `base_behind` when stale).
- **Gate:** all three recorded gates exit 0 at bcb6d862 on base 7a8bc2ed; f56b0b9e is a clean merge of fd7d5635 with the focused suites passing.
- **Not verified:** no live typed merge. Your settings set no project type yet. The dotfiles guards now accept the new reasons (dot-27g.2).

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

- **Production unchanged:** with no type set, which is true of every project today, every answer is byte for byte as before.
- **Registry not guarded yet:** docket-bzn depends on dotfiles dot-27g.2, which stops agents writing `projects.toml` and `projects.local.toml`. The merge-order check keeps this pull request waiting until that lands. Set no project type before then.
- **Guards refuse the new reasons:** they refuse the typed reasons until dotfiles teaches them (dot-hfs), so typed merges stay off until then.
- **Evidence gaps:** a gate rerun, a fix round and a prototyping skip have no head-bound gate yet, so they read not approved. Skills' sk-zss.3 records those checks, and docket's p9m.16 reads them.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
