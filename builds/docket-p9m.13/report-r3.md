# docket-p9m.13: Pull request rows, integration merge

Merged cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` into the build branch at `9e1017036ce452d20de9dfcdfa3e488420803371`. Its first parent is the published build head `7aa3a0d49dd7195691dbfb0f9dee25f2f0792b5b`. The initial `174e2cda` attempt was aborted before edits when the coordinator sent the newer tip. No rebase, push, PR update, or merge into integration.

## Conflict resolutions

| File | Resolution |
| --- | --- |
| `crates/docket-window/src/pulls.rs` | Kept integration’s shared approval operation and notice, and this branch’s background receipt and row-fact lookup. Moved the existing release-target refusal into `docket-core/src/owner_ops/pull.rs`, inside the shared publication lock and before writing a receipt. Used an explicit metadata borrow so updating row facts does not borrow the whole row. |
| `crates/docket-window/src/pulls/decision.rs` | Kept integration’s re-export of the shared state machine. Added `Release` and its three action refusals to that machine rather than keeping a second window machine. |
| `crates/docket-window/src/pulls/forge/row.rs` | Kept integration’s typed pull metadata and collision pin, and this branch’s carry and explanation fields. Moved the full check-rollup adapter to the metadata owner beside `classify` and `issues`; the window still reads the existing merge verdict for carry. Initialized both row fields in `pulls/forge.rs`. |

## Evidence

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 9e1017036ce452d20de9dfcdfa3e488420803371

- `cargo test -p docket-core --lib --locked owner_ops::tests`: 4 passed. **RED:** without the migrated release check, `approval_does_not_publish_when_the_displayed_target_is_now_a_release` returned `Ok(ApprovalNotice…)`. **GREEN:** it returns a refreshable refusal and leaves the receipt missing. The existing exact-head evidence recheck also passed.
- `cargo test -p docket-window --locked pull_buttons`: 33 passed, including the carry, blocker and release regressions from the original report. The workspace gate also reran the core carry and merge-order suites and CLI receipt tests.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. Main checkout `docket check`: `valid: true`, no errors; existing work-branch and unpublished-ticket warnings remain.
- `evidence/manifest.json` names four fresh `built-before.png` / `built-after.png` pairs at the commits above. I built the before binary from a Git archive of the integration parent and rebuilt core, window and CLI from the unchanged merge checkout for the after binary. The fixture uses a fictional Harbor repo, real clean tip merge and receipt, and local `gh` responses. All four pairs differ in the Pull requests pane. I inspected all four after images: #17 is Approved and names `3b74f24` under the receipt; #15 names `harbor-21` in red under the status with Approve still available; #12 shows Managed on GitHub under Other target branches, without actions. All scratch window PIDs exited; the owner’s display was not used.

## Review notes

- **Standards:** No open Critical or Important findings. One shared state machine handles action refusals; listing I/O remains in the background. The ticket delta against the integration parent is clean under `git diff --check`. The larger three-dot diff from the brief’s base includes inherited Markdown hard breaks in the xg4.30 report; left alone.
- **Spec:** No open Critical or Important findings. Both themes and widths preserve the approved hierarchy and action affordances: the carry explanation belongs to the receipt, the red blocker is distinct from available Approve, and the release group offers no action it cannot perform. The inherited four-pixel action inset remains as noted in the previous report; no design or copy changes were made in this round.
- **Risk:** The locked shared operation still refuses publication if the displayed target is now release-managed; the red/green test exercises the real store. Row explanations do not grant merge approval. The integration parent’s CLI JSON, merge-verdict ordering and collision pin are unchanged by the resolutions. No real GitHub calls or separate cross-tool guard comparison were run.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Terminal `t4pj` exited 0:

```text
check_gate docket-p9m.13: ok
gates feat/docket-p9m.13-pull-rows: ok
```

`gates.json` records the single command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at `9e1017036ce452d20de9dfcdfa3e488420803371` against `40833877aa09603d4933ec455ff2bb578aa23583`. The worktree is clean. No child agent sessions were started. Build, test and capture command terminals `t4p9`, `t4pb`, `t4pc`, `t4pd`, `t4pf`, `t4pg`, `t4pj`, `t4qb`, `t4qf`, `t4qh`, and `t4qn` have exited. Recapturing changed no tracked files and did not require a new gate.

## Try it

This is a native app; no devserve unit, URL, database, browser walkthrough or video applies. Recreate the four after captures with fictional data, without opening a window on the desktop:

```sh
E=~/dev/utils/docket/builds/docket-p9m.13/evidence
OUT=$(mktemp -d)
python3 "$E/capture.py" after ~/dev/utils/docket-p9m.13/target/debug/docket "$OUT"
printf '%s\n' "$OUT"
```

Open the resulting PNGs. Look for the carried receipt on #17, the red blocker with a filled Approve on #15, and the GitHub-managed release row #12 without Approve.
