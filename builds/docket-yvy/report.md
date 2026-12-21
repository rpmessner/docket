# docket-yvy — refuse incomplete filings and Go

Branch `feat/docket-yvy-refuse-incomplete`: `449d1ce`, integration merge `b0c9dab` (origin/feat/docket-dnc.37.3-split-desk at `8dc1f5a`), review fixes `3e664d9`. No push, PR, close or install. Only the pre-existing untracked `tickets/docket-yvy.md` remains. No scratch terminals or desktop windows started. Hyprland listed only PID 2143284 with the regular runtime directory.

## Changed

- Core checks the locked filing against slice 1, including children of approved epics, edits of waiting proposals and reopens. Notes, parking, closure, revocation and existing/inherited marks are preserved. No migration or new on-disk fields. `check` adds advisory gaps by ID.
- Every new direct mark goes through `Ticket::set_go` (`ticket.rs:195`), including owner CLI, drawer, New, Backlog, graph and waiting batches. Bring-back also checks the resulting proposal. `triage mark-go` is a core action, not an existing CLI spelling. No remote ticket grant verb found; remote actions here are questions/steps. Migration copies an existing approval, not a grant. Batches validate the full confirmed set before staging anything; one stale or incomplete member refuses the entire set.
- CLI prints the spec diagnostics and repair text without generic prefixes or help footers. Updated help, skill, README, fixtures and the slice 2 Visual change correction. Today's card still offers approval. A failed click shows e.g. `Not saved. test-1.1: Missing: ## Touches. Try again.` No receipt or mark. **Ship with docket-q90**: complete-only bulk selection and proactive disabled/missing-answer cards belong there. Until then a mixed selection refuses rather than silently skipping rows.

## Evidence

- Red: the old CLI accepted an incomplete chore under an approved epic (exit 0 and inherited Go). `crates/docket-cli/tests/work_approval.rs` now passes five scratch CLI cases with isolated HOME, exact spec stderr, no stdout, file-byte comparison, retry from prompts, child ID .1, label/type/body edits, check warnings, hand-written rows, repair preserving Notes, parking and reopen. The quoted example from help also files successfully.
- `crates/docket-core/tests/go.rs`: `all_grants_recheck_reviewed_work_and_refuse_mixed_batches_atomically` and `legacy_own_and_inherited_go_survive_gaps_but_no_new_mark_is_granted` passed. Tests replace reviewed files before grant, including a mixed set, and check no mark directory was created. `input_tests::wake::go_tab_batch_only_marks_the_reviewed_waiting_set` passed through the rendered GPUI controls, stale refusal, current incomplete refusal, repair and Undo.
- Main checkout `docket check`: valid true, zero errors, existing warnings. The first commit check rejected a new Markdown fixture outside document layout; with coordinator approval switched to parsing the shared `complete.ticket`. The first gate exposed the stale design expectation in the slice 1 spec fixture; corrected it and reran.
- Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh`: **exit 0**, 626 Rust test passes across all invocations including the guard's repeat boundary test, 0 failed, 0 ignored. Two expected missing evidence/recommendation messages from CLI fixtures, no build warnings. Local output `/tmp/yvy-gate-final.log`:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
text guard ok (630 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.277s

OK
```

## Review against 115609c06b823a5444f831766214d460c9533024

**Standards.** Fixed duplicated CLI/window error downcasting with `RepositoryError::incomplete`, replaced a boolean write switch with explicit proposal policy, factored check warnings and kept the merged CLI below lint limits. Existing state machines still own transitions. No open findings.

**Spec.** Important, fixed: `update --status deferred` was demanding repairs on old rows. Reproduced exit 2, now green. `repository/write.rs:127` checks both sides so replacing Notes cannot hide an incomplete waiting edit. Also verified literal title-only refusal, combined diagnostics, help example and both post-merge title-only hold fixtures. No open slice 2 findings. Not judging slice 3 layout/eligibility or unrelated integration changes.

**Risk.** Important, fixed: no batch staging before all proposals pass, stale snapshot checks and direct re-read before mark publication. Proof: locked core route matrix plus CLI and GPUI tests above. Existing advisory locks cannot serialize an arbitrary external editor ignoring them. No wire change. Caller breakage for old bodies is intentional. Overlap: #176 holds merged cleanly but added two callers in `tests/steps.rs`; patched both. Watch #175 and other CLI changes in `src/{write,main,output,catalog}.rs`, `skill.txt`, `tests/{remote,steps,write}.rs`; window overlap `go.rs` and input fixtures. No protected files changed by this build.

## External callers to route (read-only here)

In `utils/skills`, for docket only, add this to `skills/tickets/SKILL.md` (Ticket tool) and point `skills/dispatch/SKILL.md:63` Next Go at it: “File each item, even chores and epic children, with `docket new "$title" --body "$proposal"`. Follow `docket new --help`. Use exactly the headings below in order, answers underneath, before Notes. For visual changes including copy answer Yes and include design with other labels. Otherwise answer No without design. On refusal correct all gaps. Before `docket update "$id" --body "$proposal"` read `docket show "$id"` and preserve Notes and existing labels. Do not repeat a bad edit.” Leave foreman alone.

Example nonvisual proposal for `skills/dispatch/scripts/test_closeout.py:380`:

```python
proposal = '''## For you
Verify closeout in a scratch repo.
## Why now
A regression could leave sessions running.
## Touches
Scratch checkout.
## Leaves alone
Live sessions.
## How to check
Run closeout and verify the session retires.
## Risk or cost
Temporary disk space.
## Visual change
No'''
subprocess.check_output(['docket', 'new', 'Fixture', '--body', proposal], cwd=self.repo)
```

Other live callers found in that repo:

- `scripts/sync.py:132` and `scripts/test_sync.py`: replace `f"{desc} Report: {report}"` with `f"## For you\n{desc}\n## Why now\nUpstream changed. See {report}.\n## Touches\nReview of {title}.\n## Leaves alone\nInstalled skills.\n## How to check\nCompare the report with upstream and record a verdict.\n## Risk or cost\nReview time.\n## Visual change\nNo"` for review-only tasks. Keep `--labels sync`, `--json` and optional parent. Test the body too. `skills/skills-sync/SKILL.md:24`: `$TICKETS new "$title" --labels sync --body "$proposal"` (use `sync,design` for Yes).
- `skills/orient/SKILL.md:68`: capture with `$TICKETS new "$title" --body "$proposal"` only when the source supplies enough information; otherwise report the gaps, no title-only captures.
- `skills/to-tickets/SKILL.md:119` and `references/files.md:12–16`: `"$TICKETS" new "$title" --type epic --body "$epic_proposal" --json`; `"$TICKETS" new "$title" --parent "$EPIC" --body "$child_proposal" --json` (retain blockers). Put prior spec/detail in `## Details` below Visual change before Notes, not as the sole body.
- `skills/lessons/SKILL.md:39`: `$TICKETS new "$title" --type chore --labels lesson --body "$proposal"` with prior lesson/build state under `## Details`. `skills/wayfinder/SKILL.md:36–42`: keep map/child labels, types and parent, use `--body "$proposal"` with the map/question under `## Details`; preserve answers and Notes on map updates. In all forms add design to the existing label list for Yes. No external files edited.

## Try it

No web app, preview, recording or database. From this worktree run `target/debug/docket new --help`. In a disposable repo only:

```sh
bin="$PWD/target/debug/docket"
scratch=$(mktemp -d)
(cd "$scratch" && export HOME="$scratch" XDG_CONFIG_HOME="$scratch" && git init -q && "$bin" init --prefix demo && "$bin" new 'Find archived notes')
```

Expect exit 2, every missing heading, retry instructions and no ticket. In the same scratch checkout retry with the complete quoted `--body` example in help; expect a saved ID. For the automated equivalent use `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-cli --no-default-features --test work_approval`.
