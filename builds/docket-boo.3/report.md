# docket-boo.3: Blocked causes

`docket ticket-state --json` adds `blocked.count` and `blocked.causes`. The resolver follows waits across projects and counts each Blocked ticket once. It uses the existing `ticket_state::decide` answer for membership and for the state of a ticket named as a cause. Plain command output, the window, and saved records are unchanged.

When several causes qualify, the owner comes first. The next comparison is the number of distinct Blocked tickets that can reach each cause before assignment. The last comparison is the lowest natural ticket number. A circle is one candidate alongside any causes it can reach outside the circle. Its members do not automatically win or lose to an outside cause.

## JSON shape

`blocked` has this shape. The example shows one ticket cause and one assigned ticket:

```json
{
  "count": 1,
  "causes": [{
    "category": "other_work",
    "kind": "ticket",
    "ticket": {"project": "/example/docket", "id": "docket-n0r.7"},
    "label": "Stricter or looser rules for one ticket",
    "state": "finishing_up",
    "backlog": false,
    "holds_up": 1,
    "tickets": [{"project": "/example/docket", "id": "docket-n0r.17"}]
  }]
}
```

Categories appear in this order: `waiting_for_you`, `other_work`, `dates_and_machines`, then `other_reasons`. A ticket in Backlog has `state: null`, `backlog: true`, and an `In Backlog` label. An unapproved cause has `state: "needs_approval"` and a `Needs your approval` label. Both are in `waiting_for_you`. An unresolved ticket can have `project: null`; it is not treated as Backlog or unapproved.

Other kinds are `question` and `step` with a project-qualified `ask`; `planning` with a project-qualified `map`; `owner` with its originating `ticket` and `reason`; `cycle` with its lowest-numbered `anchor` and all `cycle_members`; `date` with `project` and `at`; and `other` with `project` and the recorded `reason`. The `tickets` list contains only assigned tickets in the selected scope. A circle's members can extend beyond that scope. Dates in the past say `Was due` and stay Blocked. No machine is inferred from hold text.

## Evidence

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-core --lib --locked ticket_state::` passed all 13 tests. The red runs showed an empty result for a chain, incorrect ranking and owner priority, missing or incorrect circle groups, `Due` instead of `Was due`, and an omitted unreadable wait. Logs: `/var/tmp/docket-boo.3-red-{chain,ranking,owner,circles,dates,fallback}.log` and `/var/tmp/docket-boo.3-core-final.log`.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test ticket_state` passed all three tests. The integration fixture first failed at the missing `blocked` section. A separate red run showed a missing circle when its edge returned to the current unregistered project. The passing run covers the foreign chain, circle, map group, past date, and unchanged hold bytes. The repeat-run test checks unchanged slot history and no Herdr write command. Logs: `/var/tmp/docket-boo.3-red-json.log`, `/var/tmp/docket-boo.3-red-current-r2.log`, and `/var/tmp/docket-boo.3-cli-final.log`.
- `PYTHONDONTWRITEBYTECODE=1 nice -n 19 python3 /var/tmp/docket-boo.3-ask-probe.py` printed `question: 2, step: 1, both project-qualified; saved asks unchanged` against the built CLI. The scratch fixture removed itself.
- `docket check` in `~/dev/utils/docket` returned `valid: true`, no errors, and seven existing claim warnings.

### All projects

`nice -n 19 ./target/debug/docket ticket-state --all-projects --json` exited 0 from the worktree. At 18:14 UTC, eight configured projects returned 158 open rows, including 87 Blocked tickets. All 87 distinct project-qualified ticket refs appeared exactly once across 15 groups. The independent comparison checked the full set of Blocked rows against the assigned refs, each group's list against `holds_up`, and the sum against `blocked.count`.

| Category | Groups | Tickets |
| --- | ---: | ---: |
| Waiting for you | 4 | 4 |
| Other work | 6 | 73 |
| Dates and machines | 1 | 1 |
| Other reasons | 4 | 9 |
| Total | 15 | 87 |

No project, project-warning, or slot-history errors were reported. The real run had no live Herdr answer. A second invocation also found 87 tickets in 15 groups. The CLI fixture covers a successful Herdr read. The captured JSON is `/var/tmp/docket-boo.3-live.json`.

I compared the results with `docket show` in `~/dev/utils/docket`. `docket-n0r.17` names `docket-n0r.7` directly; the group shows that cause as `finishing_up`. `docket-boo.12` waits for `docket-boo.9`, which reaches `docket-boo.4` and then `docket-boo.3`; it counts under `docket-boo.3`, not its immediate blocker. `docket-nwi` has the map label and no blockers, and appears under its own planning row. The live view kept the calendar wording on `docket-p9m.19.4` under Other reasons because the hold has no typed date; its dependent `docket-p9m.19.5` joined the same row.

## Review notes

- **Standards.** Fixed untyped JSON in the integration test and a redundant callback found by Clippy. The resolver is a pure projection, not another state machine. The adapter reuses the wait readers, and the same nearest-map lookup serves both this command and `stalled`. No open findings.
- **Spec.** Fixed the cross-project edge into an unregistered current checkout. The circle tests cover overlapping circles, a tie with outside work, a more-reached outside ticket, and an outside cause that needs the owner. Existing repository validation still refuses an invalid same-project static `blocked_by` cycle. The parser was not relaxed; recorded holds and cross-project edges can form readable circles. Decision 19's PR link remains for the merge round, as directed by the coordinator. `docket-boo.2` owns the PR evidence and returns `Cause::Pull` with a URL. Map that answer to a pull target with the containing row's project when the two branches meet. Do not add another PR read. Window rendering is out of scope.
- **Risk.** The new wire field is additive. The existing state rules and plain output are unchanged. The compiled CLI evidence proves that repeated reads leave slot history intact and send no Herdr write command. Scratch reads also left date holds and saved asks byte-for-byte unchanged. The selected repo's lane can read other configured repos as evidence, but does not count their own tickets unless they are in scope. No other open findings.

Shared with `docket-boo.2`: `crates/docket-core/src/ticket_state.rs` (module declaration only on this branch) and `crates/docket-cli/src/ticket_state.rs` (wait enumeration and report assembly). The resolver and the CLI adapter are in separate `ticket_state/blocked.rs` modules.

## Commits and final gate

- `d561ea36` resolves Blocked tickets to root causes.
- `7b27f716` exposes the cause groups in JSON.

Recorded at HEAD `7b27f7167b9b7c31f8c3d53c13ddd67e54654395` in `~/dev/utils/docket/builds/docket-boo.3/gates.json`. Exact command:

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-boo.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0: `gates feat/docket-boo.3-blocked-causes: ok`. All nine steps passed: format, Clippy, no-desktop build, workspace tests, dependency checks, lint floor, text guard, script tests, and Mac script tests. The gate took 2,830 seconds, including 1,813 seconds waiting for a slot. The worktree is clean.

Herdr terminals, all exited: `t9gx`, `t9h2`, `t9h5`, `t9h6`, `t9h7`, `t9h9`, `t9hc`, `t9hf`, `t9hg`, `t9hj`, `t9hn`, `t9hq`, `t9hs`, `t9hw`, `t9j7`, `t9jd`, `t9jt`, `t9jx`, `t9k2`, `t9k3`, `t9k6`, `t9kb`, `t9kc`. No child agents or scratch windows ran.
