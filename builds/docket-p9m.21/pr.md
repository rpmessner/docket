## Summary

Tickets: docket-p9m.21
Design: None: nothing a user sees changes.

Lets skills' dispatch (sk-zss.4) send a prototyping project's builds straight to publish, skipping review: the merge check already reads its passing gate at the pushed head, and a new read-only lookup says, before any pull request exists, whether a project's builds go through review.

```text
docket repo review-routing --json      (project checkout; no fetch, no gh, no tickets, no PR)
  prototyping                          {"project_type":"prototyping","needs_review":false}
  personal                             {"project_type":"personal","needs_review":true}
  production, or registered, no type   {"project_type":"production","needs_review":true}
  unknown, missing, ambiguous, unreadable  {"project_type":null,"needs_review":null}
  known type, factory policy unavailable   {"project_type":"<type>","needs_review":null}
```

The lookup and the merge check share one factory policy loader. The lookup is routing, not a verdict: only `docket pull show --json` judges a pull request at its head.

## Evidence

- **Already working:** docket-p9m.16's head-bound gate check makes a prototyping build that goes build → publish read `type_prototyping` on its passing gate. A new regression test passed before any change. A failed gate at that head, a stage move alone, or a personal project still return `missing`.
- **Before:** the routing test returned two nulls instead of `prototyping` and `false`, and the registered-row test two nulls instead of `production` and `true`.
- **After:** 54 CLI receipt tests pass. The lookup makes no `gh` call. Changing the cached review rule moves both the lookup and the verdict; removing the factory ref keeps the type, while the verdict refuses. Production JSON and personal verdict tests are unchanged byte for byte.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 5dbdbda6 after merging integration ebe4d3b2. Conflicts in `config.rs`, `pull/receipt.rs` and `pull/receipt/store.rs` kept both sides: integration's `ProjectMergeSettings` and row explanation, and this change's `ReviewRouting` and shared factory loader (unreadable protected paths give no review route). 54 receipt tests pass.
- **Not verified:** a live GitHub merge or an installed dispatch run.

## Merge Danger

**Door:** two-way

**Blast Radius:** cli-additive

A new read-only command; `Stages::load`, the verdict and its JSON are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
