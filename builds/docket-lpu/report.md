# docket-lpu — hold retention

Branch `fix/docket-lpu-holds-survive-sync`, clean. No push or PR.

- `3562becea2d40307a40ec00dd114d86995c5c9e0` supplied ticket
- `7b4ca20c4092e339c9cf7608ef242a0c72cefb42` fix, tests, README and decision 33a

## Cause and reproduction

`Repository::active_holds` (window model, `hold --list`, `ready --go`) compared a readiness-filtered approval with the hold's timestamp. A temporary blocker made the approval appear revoked. The old recheck also trusted a cached closed target. On the base, `in_progress` **alone** and a missing file did not erase the hold: graph readiness uses an empty live set here. The CLI and core both lost the hold when the intermediate `in_progress` version also had an open blocker (`{}` / `None` after restoration). That establishes a failure path, not the exact intermediate contents of the historical skills sync.

## Rule

`crates/docket-core/src/pickup/retention.rs` uses the state-machine-skeleton principle: the first event selects a pending state and only its matching event returns Remove.

| Evidence | Effect |
| --- | --- |
| Release | Immediate removal |
| Source closed, target closed, original Go revoked, owner resolved (event reserved for docket-ghb) | Remove only on repeat of the same reason |
| Missing, unreadable, blocked, building, or mismatched evidence | Keep record |

A full read enumerates, parses and validates the checkout and joins shared steering; both source and any ticket target must be readable. Two scans in one refresh: initial snapshot then fresh local snapshot under the main store lock, comparing the exact hold. External targets are reloaded from the same main checkout before taking that lock. Linked readers never clean up. The CLI and window show building above a hold on an in-progress row; the hold applies again on return to open.

## Verification and review vs d7dc8bfcedc726cfd7ea1bed7fdbf562b6e3130d

- Standards: hooks passed, no lint/protected or wake edits. `git diff --check` clean. `docket check` valid; existing stale Go warning docket-b1n. No scratch window opened; only existing PID 2345356 used the regular runtime directory.
- Spec: core and hermetic command regressions green for intermediate rewrites and missing source, building display, linked cleanup refusal, target reopening between reads, different end reasons, settled source closure, shadowed epic Go and original revocation. Existing cross-repo closure and explicit release tests passed. Table test covers event pairs.
- Risk: no timer or cross-process transaction with Git; two full reads can observe the same long-lived intermediate closure. Missing participants deliberately defer cleanup until readable or explicitly released. The unchanged hold format identifies Go by timestamp, so duplicate approval timestamps could delay cleanup. Owner resolution has no producer on this branch.

`scripts/gate.sh` exit 0, final tail (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (358 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```
