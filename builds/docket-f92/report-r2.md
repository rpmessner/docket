# Report: docket-f92 (build round)

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 7cf656034fb60e114bbd1f2aa618670d1b9e4caa

Branch `feat/docket-f92-recorded-pulls` in `~/dev/utils/docket-recorded`, built to the owner's picks:
- **Grouped** layout (`docket-q-3b069295edafbb2d`).
- **Branch-pattern recognition + committed owner record** (`docket-q-235a457a4d8ec193`): a pull request counts as from Docket when its head branch matches `<kind>/<repo prefix>-<ticket id>-<slug>` and names an existing regular ticket file in the linked repo's `tickets/` folder, or when the owner deliberately records it via **Record in Docket** (committing one canonical pull URL line to `recorded-pulls.txt` in the ticket folder). Stacked pull requests are recognized through an open recorded parent PR or a target branch matching the same build pattern. No `docket hold` side effect and no agent-callable record CLI command.

## What changed

- `13a40d2f` **Core, CLI, and merge-approval check:**
  - `crates/docket-core/src/config/link.rs`: `CodeLink` reads the validated committed `prefix` from `HEAD:docket.toml`.
  - `crates/docket-core/src/pull/recorded.rs`: `Recorded::load` reads committed `HEAD:recorded-pulls.txt` (rejecting symlinks, non-blobs, and malformed lines fail-closed), `prefix`, and non-symlink ticket IDs in `tickets/`; `Recorded::matches_branch` validates `<kind>/<prefix>-<code>-<slug>` against `valid_id` and existing tickets; `record_pull` writes and commits one line to `recorded-pulls.txt` inside the ticket folder using `Repository::with_write_lock` and `git commit --only -- recorded-pulls.txt` (preserving unrelated staged files, rolling back on failure, refusing dirty/symlinked files or mismatched remotes, writing nothing to the linked code repo).
  - `crates/docket-core/src/pull/receipt.rs` and `store.rs`: added `Verdict::Unrecorded` and `Store::is_recorded`, `Store::allows_pull`, `Store::check_pull`, and `Store::approved_at_pull`. Unlinked checkouts skip recorded/target checks and remain unchanged.
  - `crates/docket-core/src/remote/pulls.rs`: remote pull snapshots use `store.check_pull(&p.oid, &p.head, &p.base)` and treat `Verdict::Unrecorded` as `Some(false)`.
  - `crates/docket-cli/src/pull.rs`: `docket pull show <url> [--json]` requests `url,state,headRefOid,headRefName,baseRefName` from `gh pr view`, calls `store.approved_at_pull`, exits 0 with `approved: false`, `reason: "unrecorded"`, `approved_at: null` for unrecorded linked pulls, and prints `"pull request was not recorded by docket"` in text mode.
  - `.agents/skills/verify-merge/verify-merge.py`: updated fake `gh` for `headRefName` and added `linked-unrecorded` (`unrecorded`), `linked-recorded` (`owner_approved`), and `linked-stacked` (`wrong_target`) receipt cases.
- `3e64c93d` **Window Grouped UI, stacking, and Record in Docket:**
  - `crates/docket-window/src/pulls/decision.rs`: added `Unrecorded` and `Stacked` states to the `docket_fsm::machine!` table (both refuse `Approve`, `SendBack`, and `Retry`, override `approved`, and are excluded from `waiting` / badges / alerts) and `Scope` enum (`Allowed`, `Unrecorded`, `Stacked`, `OtherTarget`).
  - `crates/docket-window/src/pulls/refresh.rs` & `approval.rs`: `Cache` stores `docket_core::pull::recorded::Recorded`, computes `is_recorded`, cycle-safe `stacked_parent`, `is_stacked` (open recorded parent or target build branch), and `scope`.
  - `crates/docket-window/src/pulls/view.rs` & `view/actions.rs`:
    - Recorded pulls targeting `work_branch` sit at the top; stacked children sit indented directly above their parent joined by a connector thread with `"Waiting for the one below it."` and muted stripe/pill (orphan stacked pulls whose target matches a Docket build branch without an open parent PR also stay in the top section, never dropped or mislabeled `OtherTarget`).
    - Below a rule, `"Managed on GitHub · N"` lists unrecorded pulls with `"Not from Docket. Managed on GitHub."`, muted stripe/pill, and no buttons.
    - Opening an unrecorded pull card shows the **Record in Docket** primary button and `"Recording lets you approve it here."` (busy `"Recording…"` while committing, inline error on failure).
    - Applied to both single-project `pull_cards` and All-projects `combined_pulls`.
  - `crates/docket-window/src/pulls.rs` & `design.rs`: `read_pulls` loads `Recorded::load` for linked repos (fail-closed on malformed file); `Shell::record_pull` commits via `recorded::record_pull` and reloads `Recorded::load` locally without burning a GitHub API call; `Shell::approve` and `Pull::recheck` refuse unrecorded and off-target linked pulls.
- `f0be2ff8` **Code-review fixes:** removed obsolete `Store::check_target` and `Store::approved_at_target` (preventing bypass of the recorded-pull check), set `GIT_TERMINAL_PROMPT=0` and `Stdio::null()` on non-interactive git subprocesses in `recorded.rs`, and guarded `record_actions` click logging while busy.
- `679db004` & `7cf65603`: clean merges of `origin/feat/docket-dnc.37.3-split-desk` (`54adad05` and `20a275bb`).

## Evidence

- **Captures:** `~/dev/utils/docket/builds/docket-f92/evidence/manifest.json` lists all 4 selected changes (`docket-f92/list-dark-658`, `docket-f92/list-light-1198`, `docket-f92/record-light-658`, `docket-f92/record-dark-1198`), each with its own distinct Before captured at `20a275bb2f500a0759ac8e7eacf4417d186e349e` (in a clean temporary detached worktree, removed after capture) and After captured at `7cf656034fb60e114bbd1f2aa618670d1b9e4caa`.
  - All 4 After PNGs (`list-dark-658.png`, `list-light-1198.png`, `record-light-658.png`, `record-dark-1198.png`) are byte-for-byte identical (`cmp -s`) to the owner-picked Grouped mockups at `pr-assets` `50b4669d9dea8610e83fa1e0e0be387bf05cf73a`.
  - Before PNGs confirm the prior bugs at `20a275bb`: `#9` offered Approve on Local (2 waiting, including on the opened card) and `#15` sat under `Other target branches · 1`.
- **TDD & targeted tests (each observed RED before implementation, then GREEN):**
  - `docket-core`: `pull::recorded::tests` (3 tests: build branch pattern matching + symlinked/missing ticket rejection, `record_pull` committing only `recorded-pulls.txt` while preserving unrelated staged files and ignoring uncommitted edits, dirty/wrong-remote/malformed/git-symlink fail-closed).
  - `docket-cli`: `tests/receipt.rs` (15 tests, including `linked_repo_requires_recorded_pull_or_build_branch` and `linked_repo_only_approves_its_work_branch`, plus `directories.rs`, `pull.rs`, `steps.rs`).
  - `docket-window`: `pulls::decision::tests` (3 tests), `pulls::tests::linked_cache_classifies_unrecorded_stacked_and_other_target`, `input_tests::pull_buttons::recorded` (6 tests: grouped list/stack ordering & refusal, All-projects combined list, orphan target build branch stacked display, end-to-end click **Record in Docket** committing to ticket folder and enabling Approve, unlinked repo parity, and `capture_recorded_pulls`), plus existing `pull_buttons::linked` (5 tests) and `local_evidence` (3 tests — passed untouched via branch recognition).
- **Merge-approval verification (`verify-merge` at `7cf656034fb60e114bbd1f2aa618670d1b9e4caa`):**
  - `python3 -B -m unittest discover -s .agents/skills/verify-merge`: `Ran 2 tests ... OK`
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`: exited 0:
    - `docket: 17 receipt cases, 0 mismatches`
    - `Python: switched`, `shell: switched`, `Pi: switched`
    - `racing push: simulated server rejected old pin; guards refused both retries`
    - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`

## Review findings

Reviewed `6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7...HEAD` sequentially across Standards, Spec, and Risk in this session without subagents.

- **Standards:**
  - *Fixed (Important):* removed unused `Store::check_target` and `Store::approved_at_target` (`crates/docket-core/src/pull/receipt/store.rs`) so no caller can bypass recorded-pull verification; fixed clippy pedantic `too_many_arguments` / `too_many_lines` by extracting `record_actions`, `load_recorded`, and `apply_outcomes`; replaced `std::fs::write` in tests with `File::create` + `write_all`; fixed `wildcard_enum_match_arm` and `private_interfaces` warnings.
  - *Fixed (Minor):* guarded `record_actions` click handler when `busy` so clicking during `"Recording…"` does not log a duplicate `pull_click`.
  - *Open:* none. Zero `#[allow]` or `#[expect]`.
- **Spec:**
  - *Checked:* Grouped layout, exact owner copy (`"Not from Docket. Managed on GitHub."`, `"Waiting for the one below it."`, `"Record in Docket"`, `"Recording lets you approve it here."`, `"Managed on GitHub · N"`), branch-pattern recognition `<kind>/<prefix>-<id>-<slug>` with existing ticket check, stacked recognition via open recorded parent or target build branch, committed `recorded-pulls.txt` written only by the window, merge-approval check accepting either and refusing unrecorded/stacked pulls, unlinked repos unchanged.
  - *Declined to judge:* D5 formal merge-guard model (`docket-q4v`) and Mac runtime checks (out of scope for this Linux build).
  - *Open:* none.
- **Risk (Blast Radius):**
  - *Load-bearing safety fact (Proof level 4):* unlinked repos bypass recorded/target checks immediately (`Store::is_recorded` returns `Ok(true)`, `Cache::scope` returns `Scope::Allowed`), while linked repos only return `owner_approved` when `Recorded::load` succeeds fail-closed, the PR matches `HEAD:recorded-pulls.txt` or a build branch for an existing regular ticket file, `baseRefName == work_branch`, and a valid v1 owner receipt exists for the live `headRefOid`. Proven by `verify-merge.py` (17 receipt cases across Python/shell/Pi, 0 discrepancies) and `receipt.rs` (15 tests).
  - *Fixed (Important):* added `GIT_TERMINAL_PROMPT=0` and `Stdio::null()` to `git` commands in `recorded.rs` so the GUI background task cannot hang waiting on interactive stdin/prompts; removed obsolete target-only `Store` methods.
  - *Cleared:* 6-key `docket pull show --json` contract preserved; `docket guard paths --json` contract preserved; `record_pull` writes and commits strictly `recorded-pulls.txt` in the ticket folder via `--only` with rollback and preserves unrelated staged changes; stacked cycles break cleanly to `OtherTarget`.
  - *Open:* none.

## Remaining work / Not verified

- macOS test run and verification against a live GitHub linked repository on `work_mac`.
- `skills` follow-up tickets `sk-rsl` / `sk-w5j` (owned by `mac/t2d`, released on close of `docket-f92`; note that publishing needs no extra CLI step under `docket-q-235a457a4d8ec193`).
- D5 (`docket-q4v`) formal model for linked repos.

## Commits and final gate

Branch: `feat/docket-f92-recorded-pulls`
Passing HEAD: `7cf656034fb60e114bbd1f2aa618670d1b9e4caa` (merged `20a275bb2f500a0759ac8e7eacf4417d186e349e`)

- `13a40d2f` feat(pull): require recorded pulls or build branches in linked repos (docket-f92)
- `3e64c93d` feat(window): group unrecorded pulls, stack children above parents, and record in Docket (docket-f92)
- `f0be2ff8` refactor(pull): remove obsolete target-only approval API and harden record_pull (docket-f92)
- `679db004` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk
- `7cf65603` chore(docket-f92): merge origin/feat/docket-dnc.37.3-split-desk (20a275bb)

Recorded gate via `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-f92 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:
- `check_gate docket-f92: ok`
- `gates feat/docket-f92-recorded-pulls: ok`
- Receipt saved at `~/dev/utils/docket/builds/docket-f92/gates.json` (`base: 20a275bb2f500a0759ac8e7eacf4417d186e349e`, `tip: 7cf656034fb60e114bbd1f2aa618670d1b9e4caa`, `exit: 0`).
- Main checkout `docket check`: `valid: true`, `errors: []`. Working tree clean (`git status`, `git diff --check`). No scratch windows or child terminals started.

## Try it

Native GPUI desktop app: no browser preview, `devserve` unit, URL, database, walkthrough JSON, or video. To reproduce the captures and end-to-end recording check from `~/dev/utils/docket-recorded`:

```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 RECORDED_SHOTS="$out" /usr/sbin/mise exec -- cargo test -j3 --locked -p docket-window --lib pull_buttons::recorded
printf '%s\n' "$out"/*.png
```

Inspect `list-dark-658.png`, `list-light-1198.png`, `record-light-658.png`, and `record-dark-1198.png` (also saved with their `before-*.png` counterparts and `manifest.json` in `~/dev/utils/docket/builds/docket-f92/evidence/`).
