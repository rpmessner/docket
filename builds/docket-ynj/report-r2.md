# docket-ynj — Expand new proposals in Work approvals

Commit `84d7b5053efeb86effc1fa0b599d39faa1a35aed` on `feat/docket-ynj-expand-proposal`. Clean worktree. `origin/feat/docket-dnc.37.3-split-desk` was already integrated at `078c0b9d06777834e609e2422277984aae1012da`.

A complete new ticket has a chevron. Click it or press Enter or Space to read the proposal below the controls. One row opens at a time per project. Re-reading the project keeps it open; approving, keeping or removing the ticket clears it. The title still opens the reader.

## Evidence

`~/dev/utils/docket/builds/docket-ynj/evidence/manifest.json` lists eight Request::Shot captures from the same synthetic transit project. Before opening meant following the title into the reader. All four after images have **zero differing pixels** against the Expand images at `e68d0f1` (ImageMagick AE): collapsed and open at 658 × 860 and 1198 × 876.

On the base, the new tests failed on the missing Show proposal control and keyboard focus. On the branch, 17 focused window tests passed. They compare full Approve and Keep hit boxes, check rows above and below, scroll, reload, removal and return, Undo after both actions, keyboard order, three and seven answers, quote line breaks and incomplete-ticket refusals.

## Review notes

- Standards: no open findings. `go/new.rs` uses a complete disclosure transition table. Removed a redundant clone and fixed the fixture lint before the final gate. No kit or lint exceptions.
- Spec: no open findings. Adjusted icon size, background tint and quote type size to match the approved images. No changes to the reader, form validation or approval rules.
- Risk: no persistence, public API, wire, config or concurrency changes. The project reload hook checks the open ID against the new list. `proposal_refresh_and_scroll` exercised a real model install, removal and reappearance at both widths. Existing stale-write and grouped approval tests passed.

## Final checks

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 after review. Window: 585 passed, 0 failed. Advisories, bans, licenses, sources and lint floor OK. Text guard OK (977 tests, 0 expectations). Python: 10 + 3 tests OK. `docket check` valid, zero errors, 57 existing tracker warnings.

Not verified: no live desktop or owner-store interaction. Used the brief's recorded Expand decision and pinned pictures, not the real `docket question` command prohibited by the standing rules. No scratch terminals or windows started. No remaining implementation work; publication belongs to the coordinator.

## Try it

In Decisions → Work approvals, find a complete New ticket under Needs your decision. Click the chevron. Check that Approve and Keep in Backlog stay under the same points while the next ticket moves down. Open another row; the first closes. Tab from a title to its chevron and press Enter, then Space. Neither action approves work.

Native GPUI, no web preview, URL, database, walkthrough or video. To reproduce the after images without touching owner data, run from this branch: `out=$(mktemp -d); DOCKET_PROPOSAL_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 cargo test -p docket-window --locked proposal_layout; printf '%s\n' "$out"`. The test seeds a temporary Git repository and writes four PNGs.
