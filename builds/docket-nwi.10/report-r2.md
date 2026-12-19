# docket-nwi.10 report r2: COMPLETE, final gate passing

Branch `feat/docket-nwi.10-slot-settings`, HEAD `831eb343`. Not pushed. No PR. Ticket status untouched. Integration tip `5cf1ebd3` (#392) merged; nothing newer on `origin/feat/docket-dnc.37.3-split-desk` at the time of the gate.

## Summary

- Round 2 decisions applied:
  1. **Guard contract (owner review in the PR):** `crates/docket-cli/tests/guard.rs` pins the owner-command list. `capacity set` and `capacity order` are added (commit `831eb343`). This grows `owner_commands` from 14 to 16 entries.
  2. **Reconciled onto nwi.9's `docket_core::slots::SlotSettings`.** My struct is renamed `docket_core::capacity::BuildSettings` (commit `d5bfac79`). It reads the config and keeps `total: Option<u32>`, `repos`, `order`, `parked`, `caps: BTreeMap<PathBuf, u32>`. One conversion, `BuildSettings::slot_settings(&names)`, produces `slots::SlotSettings`.
- Conversion rules: projects in `ordered()` order (listed `order` first, then unlisted in `repos` order); each named by its ticket prefix from a caller-supplied map; `parked` copied; `caps` become `usize`; `total` becomes `usize`; `lending` takes nwi.9's default (`On`).
- `docket capacity` text and JSON, `capacity set`, `capacity order` and the bare read are unchanged from the earlier report.

## Owner-review note: guard-contract change

Both commands are owner-gated writes (`--owner`), so the guard's owner-command list changes:

- `docket capacity set [N|--clear] --owner`: the ticket's spelling; sets the total (same code path as `build-limit`).
- `docket capacity order <configured-root>... --owner`: the owner command for project order (`--clear` removes it).

Diff for the **dotfiles coordinator** (not applied here; `~/dev/dotfiles/agents/claude-hooks/docket-owner.py`, `MINIMUM` at line 45):

```diff
-    'owner_flags': {'--owner', '--ryan'}, 'owner_commands': {'build-limit', 'work-branch'},
+    'owner_flags': {'--owner', '--ryan'}, 'owner_commands': {'build-limit', 'capacity order', 'capacity set', 'work-branch'},
```

Without this, the hook's built-in fallback (used only when `docket guard paths` is unavailable) would not guard the two new commands. The live inventory already includes them from the guard paths output.

## Evidence

- `cargo test -p docket-core --lib capacity`: 17/17 (includes the two new conversion tests: order and caps conversion to `slots::SlotSettings`; unset total → 0; unnamed project refused with its root).
- `cargo test -p docket-cli --no-default-features --test guard --test slots --bin docket`: 12 + 1 + 7 pass.
- Final gate, closeout.py gate under the shared lock, from the main checkout: `gates feat/docket-nwi.10-slot-settings: ok`, HEAD `831eb343`.
- Gate recorded (closeout.py gate, from `~/dev/utils/docket`, HEAD `831eb343`):
  `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
  The gate script runs fmt check, clippy (deny warnings), the test suite, cargo-deny, the lint floor, the guard text check and the python unittests. Result: ok.

## Review notes (code-review: Standards, Spec, Risk)

- **Standards:** no open findings. Earlier clippy issues (disallowed methods and types in tests, `items_after_statements`, redundant qualified paths, an over-long `read`) are fixed. Diff formatted.
- **Spec:** each ticket acceptance check has a unit or CLI test: 8 → 3 guaranteed / 5 shared; parking → 2 / 6; 4 unparked on total 3 → shared 0, text "Unparked projects (4) share 3 slots."; unset total path; malformed order refused; order write keeps comments and unrelated settings. The live-week acceptance check is outside code.
- **Risk, open (not blocking):**
  - Duplicate prefixes: the conversion takes names from the caller and does not check that prefixes are unique. nwi.9's rank keys projects by name, so two projects with one prefix would collide. Suggest the caller (the nwi.9 loader) refuses duplicates.
  - Unset total becomes `total: 0` for nwi.9, so nothing can start. This matches today's "no limit configured" behaviour; the owner should confirm it is the wanted meaning for the rank.
  - `caps` are supplied by the caller. The capacity command passes only the current repo's cap; nwi.9's loader should fill caps for every configured project.
  - Public API change: `docket_core::capacity::SlotSettings` is gone (renamed `BuildSettings`). Only this branch uses it.

## Remaining work

None in this ticket's code. Follow-ups for the coordinator:
1. Apply the dotfiles `MINIMUM` diff above (dotfiles coordinator).
2. Owner review of the guard-contract change in the PR.
3. nwi.9 loader: fill per-project caps and reject duplicate prefixes before calling `slot_settings`.

## Commits (this round)

- `d5bfac79` refactor(docket-nwi.10): BuildSettings reads the config; convert into the rank's SlotSettings
- `831eb343` feat(docket-nwi.10): guard lists capacity set and order as owner commands (owner review)

Earlier commits on the branch: `45707498`, `4164c1f4`, `66b28bfa`, `e23e17f2`, `a9b014fe`, `bde8ff2a`, `9ac2f269`, `05660559`, `d2e4167d`, `ae68e592`, plus merges of `origin/feat/docket-dnc.37.3-split-desk` (up to `5cf1ebd3`).

## Try it

Not user-facing (CLI and config only; ticket says Visible: no). No preview unit, no walkthrough, no recording. Owner CLI check after the PR merges: `docket capacity --json` shows `total`, `guaranteed`, `shared`.

## Blockers / holds

None for this build.
