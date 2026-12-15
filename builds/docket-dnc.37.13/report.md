# docket-dnc.37.13 — Go in Decisions

Branch `feat/docket-dnc.37.13-go-tab` in `docket-gotab`, clean, stacked on `cfddb992d4a93e231d53ddd24e98bc0fa06a009e`. Hooks passed. No push or PR.

- `4f171f84416c4a27105e6f360d41bcbf0226583b` — core queue, owner writes, check, CLI, decision 33 and README.
- `1f29872e2e9f29e049d2021199b61dccd005af5b` — navigation, Go panel, repo counts, watch, wire state and pointer tests.
- `3b8de9480d255f7c360db00819f12d60daedd00d` — repeated Not now, batch scope and return paths.

## Try it

Run `target/debug/docket ui`. Click a repo’s green count. Click a title, then Close: the Go list returns without changing the finder. Compare `target/debug/docket ready --unmarked --json` in that checkout with `ui state` → `go_by_repo`. In a scratch checkout try Not now, Show hidden, Bring back, then hover Mark all go, confirm and Undo. No new owner command on the wire.

## Standards

`navigation.rs` adds Go, GoReading and ShowGo. GoReading tracks the return destination; the existing finder reader still handles documents, links and ticket actions. `go.rs` declares Idle / Writing / Done / Failed and applies the returned effects outside `step`. The Graph batch table controls Mark / Undo, with a separate hover and confirm preview. `RepoView` keeps scroll, hidden review and the last receipt per checkout. The row leaves on reload; Undo moves into the bar. No lint or protected-file changes.

## Spec

Core `Repository::waiting_go` uses graph readiness (including stale claims, not live builds), excludes direct and ancestor-epic approval, and admits an epic only without nonclosed children. Newest creation date first, then natural ID. Not now stores the lowercase SHA-256 of the exact file bytes under the common Git directory in `docket/not-now/<id>`. Matching entries leave the CLI, counts and approval set. Show hidden exposes Bring back, not a bulk approval of deferred tickets. `check` validates entries and warns on missing/closed tickets; `check --clean-go --owner` removes those entries. Existing ready, Graph and wake policies stay separate.

Repo names and nonzero question / pull / Go counts form one inline group, rather than stacking three corner targets. Accent, gold and ready green match the tabs. The existing 9+ cap remains; state reports exact counts. The group can take the sibling warning indicator without another corner. Expect a merge in `view.rs` with docket-dnc.40.

**Rendered review:** four repos at [658](evidence/go-658-0.png), [1198 default](evidence/go-1198-0.png), [1800](evidence/go-1800-0.png); divider at [300](evidence/go-1198-300.png), [360](evidence/go-1198-360.png), [420](evidence/go-1198-420.png). GPUI headless windows at 2×, temporary capture code removed. Composition: no overlaps; buttons below 400 px move under the text, otherwise right. Affordance: corrected static-looking titles with accent and hover underline; changed preview fill to a green edge so secondary buttons remain distinct. Fixed a hit-target regression where the center of a whole repo button could open a count instead of restoring its view. [Row receipt](evidence/receipt.png) · [hidden](evidence/hidden.png) · [restore](evidence/restore.png) · [confirm](evidence/confirm.png) · [batch Undo and empty](evidence/batch.png).

## Risk and verification

Owner checks precede writes. Store locks protect snapshot comparison, atomic publishing and receipt-bound Undo. `tests::waiting_go` rejected non-owner hide, approval and cleanup, invalid hashes and hidden approval. `go_tab_batch_only_marks_the_reviewed_waiting_set` refused an edited preview without partial writes, then marked only the two visible tickets and undid them after reload. Other rendered tests exercised four finders, count routing, repo restoration, repeated hide/restore, byte-only change and exactly one recorded wake through a fake hc. CLI stale claim test failed on unknown option before implementation and passed after. No live coordinator wake or real repo approval attempted.

[Desktop](evidence/desktop.png): silent workspace 15, isolated config/state/runtime, four scratch repos. Verified PID 3536427 and repo before capture. Watched alpha’s `go_by_repo` count go 1 → 0 on matching hash → 1 on appended newline. Closed that PID after verifying its runtime. Final `hyprctl clients -j` showed only unrelated docket PID 3497128 with `/run/user/1000`. No scratch window left. Desktop check covered counts/watch; Go interactions were rendered pointer tests, not desktop input.

Final `scripts/gate.sh` exit 0 (`target/go-final.log`), 152 window tests passed. `docket check` valid, `git diff --check cfddb99...HEAD` clean, `cargo build -p docket-cli --locked` passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (277 tests, 0 expectations)
Ran 10 tests in 0.269s
OK
```

Review against the base: no outstanding Standards, Spec or Risk findings. Sibling integration not assessed; rerun the repo badge tests after combining branches.
