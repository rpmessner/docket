# Build report: docket-xg4.23 (Round 3)

**Ticket**: `docket-xg4.23` — Shared styles from the visual system spec  
**Design**: `docket-xg4.23 docket-q-d297b184a5c845f9 b9c12479d6eb798f64844605a8028e16999a76aaaca3fb034c6c69a1b82f0fa0 Ring and slash`  
**Branch / Worktree**: `feat/docket-xg4.23-shared-styles` in `~/dev/utils/docket-sharedstyles`  
**Integration tip merged**: `1d894a5db319efccf85f616f835f9c4c7dc1d0b2` (`origin/feat/docket-dnc.37.3-split-desk`, including PRs #351, #355, and #356)  
**HEAD**: `0b654c856d29e6cbe5eb28db1582f3d44e4799a6`  
**Background processes / scratch sessions / scratch windows**: None running (verified via `manage_task list` and `hyprctl clients -j`; only user PID `2210669` on `XDG_RUNTIME_DIR=/run/user/1000`).

---

## What changed in Round 3

1. **Fixed the overlapping smudge on Graph node state marks (`crates/docket-window/src/graph.rs`, commit `16786f05`)**
   - **Root cause**: Cropping `graph-pulls-1198-light-after.png` at 3× and comparing against the owner-approved design-round capture (`ac24f54d:docket-xg4.23/graph-pulls-1198-light/after.png`) showed the overlap on `harb-1.2`, `harb-1.3`, and `harb-1.6` was not an approval check (`Icon::Approved`); Graph nodes never drew `Icon::Approved` (and `graph_nodes_always_show_ticket_id_when_zoomed_out` asserts equal ID width across approved and unapproved nodes when zoomed out). Instead, `graph.rs:927-940` still attached `docket-dnc.31`'s legacy `card.sample.light > 0` circular dot halo (`top(-unit(3)), left(-unit(3)), size(unit(14))`), which had been sized for the old `unit(8)` filled dot and collided at `(-2px, -2px)` directly on top of the `10px` `Ring and slash` spinner (`harb-1.2`) and hollow ring (`harb-1.3`, `harb-1.6`) SVGs.
   - **Fix**: Removed the legacy absolute dot halo from `Theme::state_mark_colored` in `Camera::card` so Graph nodes match the owner-approved design-round captures (`ac24f54d`) and `docs/specs/visual-system.md` ("No layout changes beyond what a style swap forces"), while keeping `Sample::light` intact for `graph/map.rs` and `graph/motion.rs`. Added a test hit target `node <id> mark` on each Graph node's state mark.
   - **Regression test (`crates/docket-window/src/input_tests/visual_system.rs`)**: Added `graph_node_marks_clear_ids_and_have_no_overlapping_halo`, rendering `harbor_fixture(1198., 920., Appearance::Light)` on Graph + Pull requests and asserting that (a) for all six nodes `mark.right() < id_box.left()` (no intersection), (b) pixels outside the top-left of `mark` where the old `-unit(3)` halo bled remain clean card surface fill on active/approved nodes, and (c) Ready nodes (`harb-1.3`, `harb-1.6`) keep a hollow center pixel matching `t.surface`.

2. **Merged latest integration tips (`e29bed26` and `1d894a5d`, commits `b9a8afa2` and `0b654c85`)**
   - Integrated PR #351 (`docket-f92` recorded pull requests, keeping `pull_section`, `push_stack`, and `Unrecorded`/`Stacked` states while applying `Theme::count_bracket` to `Other target branches (N)` and `Managed on GitHub (N)` and updating `input_tests/pull_buttons/recorded.rs`), PR #355 (`docket-a56` stale focus reclaim), and PR #356 (`docket-xg4.32` scroll cue < 2px overflow threshold).

*(Summary of full branch changes against `20a275bb2f500a0759ac8e7eacf4417d186e349e` remains as detailed in `builds/docket-xg4.23/report-r2.md`: three shared button kinds, `>= 4.5:1` text and `>= 3:1` control/active-tab contrast minimums across dark/light/low-contrast themes, Ring and slash status shapes + solid open / dashed closed Graph edges + All projects PR Status pills, bracketed totals + `> 0` waiting pill + `" · "` separators, `"picture"`/`"pictures"` wording, and unified `12px` mono ticket IDs.)*

---

## Evidence

Captured: 1d894a5db319efccf85f616f835f9c4c7dc1d0b2 0b654c856d29e6cbe5eb28db1582f3d44e4799a6

- **Evidence manifest**: `~/dev/utils/docket/builds/docket-xg4.23/evidence/manifest.json` (7 approved changes, 20 fresh PNGs — every Before recaptured at `1d894a5db319efccf85f616f835f9c4c7dc1d0b2`, every After and greyscale proof recaptured at `0b654c856d29e6cbe5eb28db1582f3d44e4799a6`, all 7 Before hashes distinct, every Before ≠ After):
  1. `docket-xg4.23/all-projects-1198-dark` — `all-projects-1198-dark-before.png` / `all-projects-1198-dark-after.png` (+ extra `all-projects-grey.png`)
  2. `docket-xg4.23/board-reader-1198-dark` — `board-reader-1198-dark-before.png` / `board-reader-1198-dark-after.png` (+ extras `board-grey.png`, `reader-658-dark-before.png`, `reader-658-dark-after.png`)
  3. `docket-xg4.23/graph-pulls-1198-light` — `graph-pulls-1198-light-before.png` / `graph-pulls-1198-light-after.png`
  4. `docket-xg4.23/list-658-light` — `list-658-light-before.png` / `list-658-light-after.png`
  5. `docket-xg4.23/list-pulls-1198-dark` — `list-pulls-1198-dark-before.png` / `list-pulls-1198-dark-after.png`
  6. `docket-xg4.23/shapes-graph-1198-dark` — `shapes-graph-1198-dark-before.png` / `shapes-graph-1198-dark-after.png` (+ extra `graph-grey.png`)
  7. `docket-xg4.23/shapes-list-1198-dark` — `shapes-list-1198-dark-before.png` / `shapes-list-1198-dark-after.png` (+ extra `list-grey.png`)
- **3× visual inspection of refreshed Graph captures**: Inspected 3× nearest-neighbour crops of `graph-pulls-1198-light-after.png`, `shapes-graph-1198-dark-after.png`, and `graph-grey.png`. Every node mark (`•` on `harb-1.1`, spinner on `harb-1.2`, hollow ring `○` on `harb-1.3` and `harb-1.6`, circle-slash `⊘` on `harb-1.4` and `harb-1.5`) renders crisp and clean with zero overlapping halo and clear separation from the mono accent ticket ID.
- **Focused regression runs** (wrapped in `timeout 600`):
  - `timeout 600 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- visual_system graph_input graph::tests graph::motion` — 25 passed, 0 failed.
  - `timeout 600 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- pull_buttons stale_focus visual_system graph_input` — 43 passed, 0 failed.

---

## Review findings

- **Standards**: Clean. `cargo fmt --all --check`, `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked`, `scripts/lint_floor.py` (`68 entries, 6 crates`), and `scripts/guard-text.sh` (`1282 tests, 0 expectations`) all pass with zero `#[allow]` and zero `#[expect]`.
- **Spec**: Clean. Graph node state marks match the owner-approved `Ring and slash` captures (`ac24f54d`) with zero smudge/overlap; newly merged PR #351 section headings (`Other target branches (N)`, `Managed on GitHub (N)`) use `Theme::count_bracket` and All projects combined PR cards cover `State::Unrecorded` and `State::Stacked` cleanly.
- **Risk**: Clean. No persistence, wire-format, CLI API, or config schema changes.
- **Open**: None.

---

## Remaining work

None.

---

## Commits (first-parent from `20a275bb`)

- `e1bbd807` — `feat(docket-xg4.23): apply shared visual system with Ring and slash status marks`
- `a2382d37` — `refactor(docket-xg4.23): unify lane_title shapes, ticket_id helper, and waiting_count tests`
- `d838a801` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (c3af265c)`
- `1ac1e1d9` — `test(docket-xg4.23): make shapes-list-1198-dark capture full-width for distinct Before pair`
- `1e29fa94` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (67668606) and fix forge_boundary`
- `bd5943e2` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (83f57520)`
- `eaa503d0` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (06fdb36c)`
- `0482c83b` — `fix(docket-xg4.23): let waiting_count_zero inherit parent font size`
- `16786f05` — `fix(docket-xg4.23): remove overlapping legacy dot halo from Graph node state marks`
- `b9a8afa2` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (e29bed26)`
- `0b654c85` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (1d894a5d)`

---

## Final gate

- **Command**:
  ```sh
  (cd "~/dev/utils/docket" && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.23 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
  ```
- **Passing HEAD**: `0b654c856d29e6cbe5eb28db1582f3d44e4799a6` (base `1d894a5db319efccf85f616f835f9c4c7dc1d0b2`)
- **Output**:
  ```text
  check_gate docket-xg4.23: ok
  gates feat/docket-xg4.23-shared-styles: ok
  ```
- **Receipt**: `~/dev/utils/docket/builds/docket-xg4.23/gates.json` (`exit: 0`, recorded at `2026-12-18T16:46:55.583227+00:00`).

---

## Try it

- **Preview**: None (desktop GPUI window app; `Browser checks: None` in brief).
- **Verify locally**: From `~/dev/utils/docket-sharedstyles`, run `timeout 600 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- visual_system` to run the rendered assertions, or inspect the refreshed 20 PNGs in `~/dev/utils/docket/builds/docket-xg4.23/evidence/`.
