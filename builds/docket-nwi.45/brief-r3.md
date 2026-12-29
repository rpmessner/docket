# Brief: docket-nwi.45

## This build
- Ticket: docket-nwi.45
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.45-after-pick-kind on fix/docket-nwi.45-after-pick-kind
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.45-after-pick-kind
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-nwi.45/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Once a design round ends and its pick is approved, the slot line waits for, and grants, the build (`after_pick`), not another design round. The wait records stop naming `design_round` for that ticket. `docket ready --go` and `docket capacity --json` agree on the job.


## This round
Tip merge of main at 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 into https://github.com/rpmessner/docket/pull/560 at 4fe97fb4d11546f407cbcb9eaba5d19d7d95988a failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-cli/src/output.rs
    Auto-merging crates/docket-cli/src/slots.rs
    Auto-merging crates/docket-cli/tests/slots.rs
    CONFLICT (content): Merge conflict in crates/docket-cli/tests/slots.rs
    Auto-merging crates/docket-core/src/slots/reading.rs
    CONFLICT (content): Merge conflict in crates/docket-core/src/slots/reading.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-cli/tests/slots.rs'
    Recorded preimage for 'crates/docket-core/src/slots/reading.rs'

## Read first
- `AGENTS.md`; `docket show docket-nwi.45` in `~/dev/utils/docket`.
- `crates/docket-core/src/slots/reading.rs`: `observe`, the `first_join` / `open.joins` / `open.stays` logic and how `record.job` is set. `JobKind::finishing()` and `notice.rs`.
- `.agents/skills/verify-collisions/SKILL.md` and `verify-slots` (the lifecycle model) before changing the lifecycle.


## Tickets
docket-nwi.45

## Skills
- `tdd`: a wait-history fixture where a ticket waits as design_round, the round reports, the design question is answered and the pick approved. On the next read it waits with the build job kind, and a grant names that kind. A ticket still needing design keeps design_round. A granted design round still running is not re-kinded.
- `verify-before-claiming`.


## Decisions already made
- Recompute the waiting job kind when the ticket's open job changes while it waits (not only at first join). Do not re-kind an active grant or a running job.
- No wire format change unless needed; if a field changes, name it in the report.


## Scope and boundaries
- `Paths:` reading.rs, notice.rs, `crates/docket-cli/src/output.rs`, plus tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings touching `reading.rs`, both publishing now: docket-nwi.37 (a stopped first build rejoins; changes `observe` and `first_join`) and docket-nwi.33 (exact grant redeem). docket-p9m.19.12 (claim release) just merged. Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The new tests pass and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.45 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.45 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.45 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.45-after-pick-kind. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
