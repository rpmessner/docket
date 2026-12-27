## Summary

`docket ticket-state --json` adds `blocked.count` and `blocked.causes`. The resolver follows waits across projects and counts each Blocked ticket once. It uses the existing `ticket_state::decide` answer for membership and for the state of a ticket named as a cause. Plain command output, the window, and saved records are unchanged.

When several causes qualify, the owner comes first. The next comparison is the number of distinct Blocked tickets that can reach each cause before assignment. The last comparison is the lowest natural ticket number. A circle is one candidate alongside any causes it can reach outside the circle. Its members do not automatically win or lose to an outside cause.

Tickets: docket-boo.3

### JSON shape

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

## Try it

```sh
docket ticket-state --all-projects --json | jq '.blocked | {count, groups: [.causes[] | {category, label, holds_up}]}'
```

The group sizes add up to `count`, and the groups that wait on you come first.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Read-only; the `blocked` field is additive, and plain output, the window and saved records are unchanged. The link from a pull-request cause (decision 19) lands when docket-boo.2 meets this branch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
