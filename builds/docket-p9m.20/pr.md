## Summary

Tickets: docket-p9m.20
Design: None: nothing a user sees changes.

The merge check can now say exactly what a personal or prototyping pull request still needs at its head, from the same evaluation that decides the merge. It feeds docket-sux's picked Inline requirements design (one chip per missing item); nothing is shown yet.

```text
Store::merge_evaluation(url, head) -> { url, head, project_type, typed_route, verdict }
  verdict      = merge_verdict(...)            same evaluator, unchanged
  project_type   personal | prototyping | production | unknown
  typed_route    per requirement: met | unmet | unreadable
                   gate evidence at this head; clean review (personal; carried review counts)
                 refusal: ProtectedPath | OneWay, only when positively identified
                 not applicable | policy unavailable | not evaluated
only `verdict` says whether this head may merge, and by which route
```

No CLI field, command, wire version, window behaviour or approval write changes.

## Evidence

- **Before:** all 7 initial explanation tests failed against a stub that returned `NotEvaluated` or `Unknown`.
- **After:** 11 explanation tests pass, each comparing `merge_evaluation().verdict` with `merge_verdict` for the same inputs. They cover personal with two, one or no unmet requirements, prototyping with no gate, protected renames and one-way changes, unreadable checks, unavailable policy and metadata, production, a moved head, an exact owner approval, carried review and release preflight. The core library's 233 tests pass.
- CLI, window and core test directories are byte for byte unchanged, and the 49 CLI receipt tests pass, including exact v1 JSON. `verify-merge` with the local guards: 10,080 linked and 9,072 record states, 79 receipt and 5 carry cases, 0 mismatches.
- Gate (`scripts/gate.sh` with a scratch `XDG_RUNTIME_DIR` and `HC_SOCKET` and no real `hc` on PATH, while docket-nwi.31 is open) exit 0 at ec09d727 after merging integration 5ee53984; the one conflict (`pull/receipt/store.rs`, two methods inserted at the same spot) kept both.

## Merge Danger

**Door:** two-way

**Blast Radius:** core-additive

A new read-only function beside the merge verdict; the verdict and every existing reader are unchanged. It touches the same policy loader as #473, so whichever merges second takes a small merge.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
