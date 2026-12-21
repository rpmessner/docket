# Report: docket-f92 (integration sync & conflict resolution)

Captured: 06fdb36c5fd588b92ca3099d0283ae0123025466 9d79701c829c4540b2b33dd88ef2ddab69e2e31b

Branch `feat/docket-f92-recorded-pulls` in `~/dev/utils/docket-recorded` merged cleanly through the latest `origin/feat/docket-dnc.37.3-split-desk` tip `06fdb36c5fd588b92ca3099d0283ae0123025466` (PRs #342–#354), keeping both sides' behaviour, recapturing all 4 Before/After pairs, and passing both the full gate and `verify-merge` at `9d79701c829c4540b2b33dd88ef2ddab69e2e31b`.

## What changed in this round

- `e6291d56` **Merged `origin/feat/docket-dnc.37.3-split-desk` (`c3af265c`, PRs #342–#349):**
  - Resolved `crates/docket-window/src/pulls/view.rs` keeping all three features intact:
    - `docket-xg4.3`: kept `waiting_header` in both `pull_cards` and `combined_pulls` (muted `"Nothing waiting"` at 0 and tinted `"{count} waiting"` pill above 0).
    - `docket-xg4.14`: placed `HEADER_HELP` directly above the recorded pull cards when `!recorded.is_empty()` and removed the legacy bottom help text.
    - `docket-f92`: kept `push_stack`, `recorded`/`stacked`/`orphan_stacked`/`other_target`/`unrecorded` grouping, `Other target branches · M`, and `Managed on GitHub · N`.
  - Updated `crates/docket-window/src/input_tests/pull_buttons/recorded.rs`:
    - Updated `all_projects_combined_groups_unrecorded_and_stacks` to assert the split `waiting_header` hit targets (`"1 waiting"` and `"Oldest first"`).
    - Raised `linked_session_toned` height from `790.` to `920.` (matching `header_note.rs`) so `#15`, `#14`, `Managed on GitHub · 1`, and `#9` (including `"Not from Docket. Managed on GitHub."`) all render without clipping below the top `HEADER_HELP` note and `s.hit("Pull alpha #9")` lands inside the viewport at 658px.
- `a652344b` **Merged `origin/feat/docket-dnc.37.3-split-desk` (`67668606`, PRs #344 & #350):** clean merge with zero conflicts.
- `8cb8384b` **Merged `origin/feat/docket-dnc.37.3-split-desk` (`bf6b2626`, PR #352 signed far approval):**
  - Resolved `crates/docket-core/src/pull/receipt/store.rs`: added `Store::provenance_pull(&self, head, head_ref_name, base_ref_name) -> Result<Provenance, Verdict>` (checking `valid_head`, `allows_pull` for both recorded status and target branch, then `provenance` for v1 local and v2 paired signed receipts) and delegated `approved_at_pull` to it; kept `Store::is_recorded`, `Store::allows_pull`, and `Store::check_pull` with no obsolete target-only bypass methods.
  - Resolved `crates/docket-core/src/remote/pulls.rs`: called `store.provenance_pull(&p.oid, &p.head, &p.base)` so remote snapshots populate `approved_from` and `approved_at` from v2 receipts while still returning `Some(false)` on `Verdict::Unrecorded` and `Verdict::WrongTarget`.
- `74d0adfa` **Merged `origin/feat/docket-dnc.37.3-split-desk` (`83f57520`, PR #353 check-ins footer):** clean merge with zero conflicts.
- `9d79701c` **Merged `origin/feat/docket-dnc.37.3-split-desk` (`06fdb36c`, PR #354 `scripts/updater_checks.py`):** clean merge with zero conflicts.

(Prior implementation commits `13a40d2f`, `3e64c93d`, `f0be2ff8`, `679db004`, and `7cf65603` are documented in `~/dev/utils/docket/builds/docket-f92/report-r2.md`.)

## Evidence

- **Captures:** `~/dev/utils/docket/builds/docket-f92/evidence/manifest.json` lists all 4 selected changes (`docket-f92/list-dark-658`, `docket-f92/list-light-1198`, `docket-f92/record-light-658`, `docket-f92/record-dark-1198`), each freshly recaptured at 920px height:
  - **Before** (`before-list-dark-658.png`, `before-list-light-1198.png`, `before-record-light-658.png`, `before-record-dark-1198.png`): captured at `06fdb36c5fd588b92ca3099d0283ae0123025466` from a temporary detached worktree (removed immediately after capture). Shows `2 waiting` pill, top `HEADER_HELP`, check-ins footer, `#9` offering Approve on Local, and `#15` under `Other target branches · 1`.
  - **After** (`list-dark-658.png`, `list-light-1198.png`, `record-light-658.png`, `record-dark-1198.png`): captured at `9d79701c829c4540b2b33dd88ef2ddab69e2e31b`. Visually verified: `1 waiting` pill, top `HEADER_HELP` above the cards, `#15` stacked above `#14` with connector thread and `"Waiting for the one below it."`, `#14` approvable, `Managed on GitHub · 1` rule with `#9` (`"Not from Docket. Managed on GitHub."`), opened `#9` with **Record in Docket** and `"Recording lets you approve it here."`, and PR #353's check-ins footer intact.
- **Targeted & cross-feature checks (all GREEN at `9d79701c829c4540b2b33dd88ef2ddab69e2e31b`):**
  - `docket-core`: `receipt` (8/8, including v2 paired receipts), `signed_approval` (8/8), `pull::recorded::tests` (3/3).
  - `docket-cli`: `receipt` (16/16, including `linked_repo_requires_recorded_pull_or_build_branch`, `linked_repo_only_approves_its_work_branch`, and `paired_v2_receipt_keeps_exact_six_key_v1_verdict_and_survives_unpair`).
  - `docket-window`: `pull_buttons::recorded` (6/6), `pull_buttons::linked` (5/5), `pull_buttons::header_note` (2/2), `zero_waiting` (3/3), `machines::studio` (7/7), `checkins` (6/6), `scroll_cue` (7/7), `topbar` (11/11).
- **Merge-approval verification (`verify-merge` at `9d79701c829c4540b2b33dd88ef2ddab69e2e31b`):**
  - `python3 -B -m unittest discover -s .agents/skills/verify-merge`: `Ran 2 tests ... OK`
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`: exited 0:
    - `docket: 18 receipt cases, 0 mismatches` (includes both `docket-vbl` v2/v3 cases and `docket-f92` `linked-unrecorded`, `linked-recorded`, `linked-stacked`)
    - `Python: switched`, `shell: switched`, `Pi: switched`
    - `racing push: simulated server rejected old pin; guards refused both retries`
    - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`

## Review findings

Reviewed conflict resolutions and the full diff against `06fdb36c5fd588b92ca3099d0283ae0123025466` across Standards, Spec, and Risk in this session without subagents.

- **Standards:**
  - *Checked:* `cargo fmt --all --check`, `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked`, `cargo deny --locked check`, `scripts/lint_floor.py`, `scripts/guard-text.sh`, and Python script tests all pass cleanly. Zero `#[allow]` or `#[expect]`.
  - *Open:* none.
- **Spec:**
  - *Checked:* every merged PR's behaviour (`docket-xg4.3` waiting pill, `docket-xg4.14` top help note with no bottom ink, `docket-vbl` v2 signed receipt provenance, `docket-xg4.5` scroll cues, `docket-xg4.6` topbar, `docket-2ht.6` check-ins footer) coexists with `docket-f92` Grouped layout, stacking, **Record in Docket**, and merge-approval enforcement.
  - *Open:* none.
- **Risk (Blast Radius):**
  - *Checked:* `Store::provenance_pull` gates both v1 local receipts and v2 paired signed receipts behind `allows_pull` (`is_recorded` + `allows_target`) before validating receipt provenance, so neither local nor remote signed approval can bypass recorded-pull enforcement in a linked repository; unlinked repositories remain unaffected.
  - *Open:* none.

## Remaining work / Not verified

- macOS test run and verification against a live GitHub linked repository on `work_mac`.
- `skills` follow-up tickets `sk-rsl` / `sk-w5j` and D5 (`docket-q4v`) formal model for linked repos.

## Commits and final gate

Branch: `feat/docket-f92-recorded-pulls`
Passing HEAD: `9d79701c829c4540b2b33dd88ef2ddab69e2e31b` (merged `06fdb36c5fd588b92ca3099d0283ae0123025466`)

- `e6291d56` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (c3af265c)
- `a652344b` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (67668606)
- `8cb8384b` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (bf6b2626)
- `74d0adfa` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (83f57520)
- `9d79701c` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (06fdb36c)

Recorded gate via `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-f92 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:
- `check_gate docket-f92: ok`
- `gates feat/docket-f92-recorded-pulls: ok`
- Receipt saved at `~/dev/utils/docket/builds/docket-f92/gates.json` (`base: 06fdb36c5fd588b92ca3099d0283ae0123025466`, `tip: 9d79701c829c4540b2b33dd88ef2ddab69e2e31b`, `exit: 0`).
- Working tree clean (`git status`, `git diff --check`). No scratch windows or child terminals started. Branch not pushed.

## Try it

Native GPUI desktop app: no browser preview, `devserve` unit, URL, database, walkthrough JSON, or video. To reproduce the captures and end-to-end recording check from `~/dev/utils/docket-recorded`:

```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RECORDED_SHOTS="$out" /usr/sbin/mise exec -- cargo test -j3 --locked -p docket-window --lib pull_buttons::recorded
printf '%s\n' "$out"/*.png
```

Inspect `list-dark-658.png`, `list-light-1198.png`, `record-light-658.png`, and `record-dark-1198.png` (also saved with their `before-*.png` counterparts and `manifest.json` in `~/dev/utils/docket/builds/docket-f92/evidence/`).
