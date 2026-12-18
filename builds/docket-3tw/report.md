# docket-3tw · Design round only

**Recommend marked.** The point of local evidence on a linked repo is confidence that private screenshots never leave the machine. A quiet `On this machine` pill in the PR evidence panel, design question card, and viewer dock confirms that at a glance without competing with status colors. In the missing-picture state, naming the missing path on disk plus offering `Check again` (alongside `Send back`) lets the owner either restore/recapture locally or bounce the PR immediately. `quiet` avoids the pill when everything is present, but forces you to infer locality from the repo header and gives no local recheck control.

Throwaway commit `8c58199f` on `design/docket-3tw-local-evidence` (from integration tip `7c5c9450d97f17372f8ccf8cbabefc59e30115af`). Do not merge. No product implementation, live windows, or child terminals. Coordinator published `9c257b85dbb57b73a4623565b567793a9284ab09` and filed `docket-q-6da211668298f8fd`.

## Design pack

- **Data**: Skipped — no table or column changes (mockup round only; real build will store repo-relative local paths instead of `pr-assets` URLs for linked repos).
- **State**: Skipped for static mockup render variants, with one behavioral note for the real build: in `pulls/decision.rs`, a missing local picture (`picture::State::Replace`) should enter `decision::State::MissingEvidence` (not `Checking`) so `Approve on Local` stays disabled and `Send back` is immediately actionable.
- **Flows**: Skipped — both Data and State are skipped in this mockup round.
- **UI**:
  - **PR card — ready**: Unlinked repos (`today`) keep `Design evidence ready · 2 pictures` and `View 2 screenshots · 1 pair`. `quiet` keeps the exact same ready look; `marked` reads `Design evidence ready · 2 local pictures` with an `On this machine` pill (`Icon::Monitor`, accent wash).
  - **PR card — missing local picture blocking approval**: Both options disable `Approve on Local`, enable `Send back`, and drop the screenshot button count to only available files (`View 1 screenshot`).
    - `quiet`: header `Not ready · 1 of 1 change needs fixes`; picture row `Local picture not found: builds/photo-3/after.png. Kept on this machine, not uploaded — ask the coordinator to recapture it.`; blocker note `Design evidence is missing`.
    - `marked`: header `Not ready · 1 local picture missing` + `On this machine` pill; picture row `Missing on this machine: builds/photo-3/after.png. Local pictures are never uploaded — recapture or restore the file, then check again.` + `Check again` button; blocker note `Missing local picture blocks approval`.
  - **Design question card**: `today` and `quiet` show `View 8 images`; `marked` shows `View 8 local images` + `On this machine` pill beside `Open a preview to enlarge it`.
  - **Picture viewer**: Both options show the repo-relative local path (`album · builds/photo-3/after.png` in paired mode, `builds/photo-3/after.png` in single mode) and switch the external button tooltip to `Open in image viewer`. `marked` adds the `On this machine` pill beside the path in the viewer dock.
  - **Loading / empty / error**: Unchanged for unlinked repos; linked repos read local files directly (no GitHub download retry).

## Evidence

Folder `~/dev/utils/docket-localevidence/.pi/design/docket-3tw/`.
Local `today/pull-dark-1198.png` → published `docket-3tw/pull-ready-dark-1198/current.png`; local `today/design-light-658.png` → published `docket-3tw/design-card-light-658/current.png`; local `<option>/<change>.png` → published `docket-3tw/<change>/<option>.png`.
Headless whole-window `Request::Shot`, made-up `alpha` ticket project (`./darkroom`, `develop`, `silverleaf/darkroom`), 658 and 1198, dark and light, 16 pictures total.

### today · Current pr-assets baseline

pull-ready-dark-1198 — Unlinked repo pull request card with pr-assets evidence ready.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-ready-dark-1198/current.png?raw=true
design-card-light-658 — Unlinked repo design question card with pr-assets previews.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/design-card-light-658/current.png?raw=true

### quiet · Same as today; local only when missing or in the viewer path

pull-ready-dark-1198 — Linked repo PR card with local evidence ready (unchanged from today).
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-ready-dark-1198/quiet.png?raw=true
pull-missing-dark-658 — Missing local picture blocks approval at 658 dark; Send back active.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-missing-dark-658/quiet.png?raw=true
pull-missing-light-1198 — Missing local picture in 1198 light split view alongside tickets.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-missing-light-1198/quiet.png?raw=true
design-card-dark-1198 — Design question card with local option mockups (unchanged chrome).
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/design-card-dark-1198/quiet.png?raw=true
design-card-light-658 — Narrow light design question card with local option mockups.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/design-card-light-658/quiet.png?raw=true
viewer-dark-1198 — Paired picture viewer showing relative local path in the dock.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/viewer-dark-1198/quiet.png?raw=true
viewer-light-658 — Single picture viewer showing relative local path in light mode.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/viewer-light-658/quiet.png?raw=true

### marked · Explicit "On this machine" badge, path, and Check again

pull-ready-dark-1198 — Linked repo PR card with "2 local pictures" and "On this machine" pill.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-ready-dark-1198/marked.png?raw=true
pull-missing-dark-658 — Missing local picture blocks approval with path, "On this machine" pill, and Check again.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-missing-dark-658/marked.png?raw=true
pull-missing-light-1198 — Missing local picture in 1198 light split view with Check again and Send back.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/pull-missing-light-1198/marked.png?raw=true
design-card-dark-1198 — Design question card with "View 8 local images" and "On this machine" pill.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/design-card-dark-1198/marked.png?raw=true
design-card-light-658 — Narrow light design question card with local indicator pill.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/design-card-light-658/marked.png?raw=true
viewer-dark-1198 — Paired picture viewer with "On this machine" pill beside local path.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/viewer-dark-1198/marked.png?raw=true
viewer-light-658 — Single picture viewer in light mode with "On this machine" pill beside local path.
Image: https://github.com/rpmessner/docket/blob/9c257b85dbb57b73a4623565b567793a9284ab09/docket-3tw/viewer-light-658/marked.png?raw=true

## Implementation plan after selection

1. **Core path & validation (`docket-core`)**: When a repo has a configured `code_repo` link, accept ticket-repo-relative local image paths (confined beneath the ticket checkout root via `docket_platform::open_beneath`, rejecting `..`, symlinks outside root, and `pr-assets` upload requirements) in design questions and PR design-review evidence. Keep unlinked repos strictly on `pr-assets`.
2. **Local picture loading (`docket-window`)**: Load local evidence images from the ticket checkout root through the same decode/size/dimension guard (`pulls/images.rs`) without calling `gh` or network fetch. Open external viewer via `evidence::desktop_image` (`Open in image viewer`) instead of a browser URL.
3. **Approval gating & UI (`docket-window`)**: Treat missing/unreadable local files as `decision::State::MissingEvidence` so `Approve on Local` is disabled and `Send back` is active. Apply the owner's selected visual treatment (`quiet` or `marked`) across `pulls/checklist`, `pulls/view/actions`, `questions/design/view`, and `viewer/dock`, including wiring `Check again` to re-stat/re-decode local files if `marked` is chosen.
4. **Tests**: Verify linked repo local design question + PR evidence load with zero network/upload calls, missing/deleted local file blocks approval and recovers on restore, and unlinked repos keep `pr-assets` parity.

## Review notes

Reviewed `7c5c9450d97f17372f8ccf8cbabefc59e30115af...8c58199f` in session.

- **Standards**: No Critical or Important findings. All mockup hooks are strictly `#[cfg(test)]` with a thread-local defaulting to `Today`; no lint exemptions or production changes. `ux-critique` caught and fixed three visual defects before publishing: (1) `pulls/checklist.rs` used window width `>= 900` instead of decision-pane width, causing awkward mid-path line wrapping in 1198 split view; switched mockup to stack when `decision_width() < 700`; (2) `RenderImage` BGRA channel order in synthetic viewer frames fixed from orange to cool blue/emerald; (3) missing-picture PR card screenshot count adjusted to `View 1 screenshot` to match the 1 available picture. Brand lens skipped (no brand files).
- **Spec**: Covers `today` baseline plus two distinct options (`quiet` and `marked`) across all three required surfaces (PR evidence ready + missing blocking approval, design question card, picture viewer) at 658 and 1198, dark and light, in 16 pictures total. Real filesystem reads, path confinement, and non-upload enforcement are deferred to the build round.
- **Risk**: No persistence, wire, shared settings, or public API changes. Thread-local defaults to `Today`, leaving existing tests unaffected. Discard prototype commits after selection.

## Final checks

- Passing HEAD: `8c58199f` on `design/docket-3tw-local-evidence` (clean worktree).
- Recorded gates via `closeout.py gate docket-3tw`:
  - `/usr/sbin/mise exec -- cargo fmt -p docket-window --check`
  - `git diff --check`
  - `RUST_TEST_THREADS=1 nice -n 19 /usr/sbin/mise exec -- cargo test -j4 --locked -p docket-window --lib -- capture_local_evidence linked_header only_blockers_can_request_a_fix` (3 passed, 0 failed)
- Verified 16/16 published blobs at `9c257b85dbb57b73a4623565b567793a9284ab09` byte-identical to local PNGs in `.pi/design/docket-3tw/`.
- No full product gate, live windows, child terminals, or Try it for this design-only round.
