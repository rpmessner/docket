# docket-nwi.10 report: PARTIAL (final gate blocked on a guard-contract decision)

Branch `feat/docket-nwi.10-slot-settings`, HEAD `ae68e592`. Not pushed. No PR. Ticket status untouched.

## Summary

- `[builds] global` keeps its value and now means the total (`docket capacity`).
- `[builds] order` added: project roots, top first. Read and written under the existing config lock; unrelated settings and comments survive a write. Malformed order (wrong type, empty entry, repeated project) is refused on read and on write.
- `docket capacity` text and JSON show total, guaranteed and shared. Text: `Builds: 8 in total · 3 guaranteed · 5 shared.`; when unparked projects exceed the total: `Unparked projects (4) share 3 slots.` Unset total keeps the existing `no limit configured` path. JSON adds `total`, `guaranteed`, `shared` (nulls when unset). `limit` is unchanged.
- `docket capacity set [N|--clear] --owner` added (ticket spelling). `docket build-limit` still works and routes to the same code.
- Owner order command: `docket capacity order <configured-root>... --owner` (`--clear` removes it). Roots must be configured projects; repeats and unknown projects are refused. JSON returns `{order}`.
- Bare `docket capacity` still reads: the parser exempts `capacity` from the "missing subcommand" rule, as it already did for `ui`.

## Evidence

- `cargo test -p docket-core --lib capacity`: 15/15 pass (shared/guaranteed table from the ticket: 8/3 → 3/5, park → 2/6, 4 unparked on total 3 → shared 0; unlisted projects rank last; malformed order refused; order write keeps comments; empty order removes the key).
- `cargo test -p docket-cli --no-default-features --test slots --test pickup --test graph --test help --test stalled --test local_setup --test write --test documents`: all pass (the regression sweep caught and fixed bare-`capacity` breakage).
- Final gate (closeout.py gate, under the shared lock, from the main checkout): `check_gate` ok; `scripts/gate.sh` fails on the guard test below. fmt, clippy and the earlier test binaries pass at this HEAD.

## Blocker

`crates/docket-cli/tests/guard.rs::guard_contract_changes_require_review_even_when_a_store_is_empty` pins the owner-gated command list. The two new owner-only writes grow it from 14 to 16. I have not edited the pinned list: the test name says contract changes require review. Question sent to the coordinator with options (a) approve and update the pinned list, or (b) drop the `capacity set` spelling. Awaiting answer.

## Review notes (code-review, Standards / Spec / Risk)

- Standards: fixed clippy disallowed methods and types in test code (`fs::write`, `serde_json::Value`, `from_utf8_lossy`), `items_after_statements`, redundant qualified paths, and an over-long `read` (text split into `text()`). Open: none.
- Spec: every acceptance check in the ticket's Acceptance list is covered by a unit or CLI test except the live-week check (outside code). Open: none in code.
- Risk: the order write and the total write both go through `edit_config` under the config lock; a malformed existing order is refused by reads and replaced only by an explicit owner set. Public API: `Limits` gains a field (`order`); `Limits` derives `Default` so the window callers are unaffected. Wire format: JSON adds fields; `limit` kept.

## Open / for the coordinator

1. Guard contract decision above (blocking the final gate).
2. Two `SlotSettings` types now exist in docket-core: nwi.9's `docket_core::slots::SlotSettings` (`total: usize`, `projects: Vec<ProjectSlots>`, `lending`) and mine in `docket_core::capacity` (`total: Option<u32>`, `repos`, `order`, `parked`, `caps: BTreeMap<PathBuf,u32>`). They compile side by side. My caps are `u32` and my projects are keyed by path, not by prefix; nwi.9 wants prefix names, resolved order, and usize caps. I have not reshaped mine. Reconcile onto nwi.9's type after you choose, or tell me to switch now.
3. Caps: `SlotSettings::new` takes caps from the caller. The capacity command only knows the current repo's cap, so it passes one entry; nwi.9's loader should fill the rest.
4. Discovered, not created as tickets: `docket capacity set` is new spelling for the ticket; the window's Builds panel still says "Global" (D10/D11 territory, untouched).

## Try it

Not user-facing in the window (CLI and config only, ticket says Visible: no). No preview unit, no walkthrough, no recording. CLI try-it for the owner after the gate passes: `docket capacity --json` (shows total/guaranteed/shared); `docket capacity set 8 --owner`; `docket capacity order <root> --owner`.

## Commands for the closeout gate record

Pending the coordinator's answer. The gate command recorded so far: `scripts/gate.sh` under `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`; passing HEAD not yet reached.
