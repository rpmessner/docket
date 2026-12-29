# Brief: docket-boo.14

## This build
- Ticket: docket-boo.14
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.14-foreign-lookup on fix/docket-boo.14-foreign-lookup
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-boo.14-foreign-lookup
- Base: 44abba5bde0587149783dcddf11e50bf8b1cd94c
- Report: ~/dev/utils/docket/builds/docket-boo.14/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-boo.14: when docket can't read another project's blocker (error, timeout, busy or locked checkout), the dependent ticket stays blocked, or reports an explicit unknown with the error. It never shows as stalled or ready. Coordinators' Stop hooks read `stalled --json` and `ready --go --json`, and today a transient failed lookup sends them to tickets that are fine.


## Read first
- `AGENTS.md`; `docket show docket-boo.14` in `~/dev/utils/docket`.
- The ticket state's foreign-blocker resolution in docket-core (how `stalled`, `ready` and `ready --go` follow `blocked_by` into other projects). Also `docket check`'s `foreign_blockers[].error`, which already records a lookup failure.
- `crates/docket-core/src/consumer_contract.json`, for any new `accounted.kind`. If docket-z06 (contract v2, publishing) has merged, add it to v2; otherwise add it as an addition to v1, as docket-nwi.70 did, and say which.
- Readers of these fields: `~/.claude/hooks/stalled-go.py` and `~/dev/utils/skills/skills/dispatch/scripts/go-state.py`. Read them only, and report what they'd need for a new kind.


## Tickets
docket-boo.14

## Skills
- `diagnosing-bugs`: first reproduce with a real CLI test. A foreign project whose lookup fails (an unreadable checkout, or a held lock with a short timeout) must not make the dependent ticket `stalled`, `unclaimed` or ready. Report the exact code path that turns the failure into "cleared".
- `tdd` at the CLI seam:
  - a failed lookup gives blocked_by, or the unknown kind with the error, in `stalled --json`, `ready --json` and `ready --go --json`;
  - a successful lookup of a closed blocker still clears it;
  - an open blocker still blocks.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Never treat a failed read as a cleared blocker. Prefer keeping `blocked_by` with an error field. Add a new kind only if existing readers would misread that.
- No retries or longer timeouts as the fix; the result must be honest when a read fails.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-z06 (contract v2), docket-8xg.1 (adds a paused pickup to `ready --go` and `stalled`), #644 docket-boo.2 (pull and start-order causes in the same ticket state; republishing), docket-nwi.70, docket-n0r.8.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The reproduction fails first and passes after the fix; the other cases pass.
- Final gate, recorded from the main checkout:
  `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.14 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Report with the cause, the JSON shape for a failed lookup, what the hooks and go-state need (if anything), `## Try it` and `## Review notes`. Send `[docket-boo.14 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-boo.14 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-boo.14-foreign-lookup. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
