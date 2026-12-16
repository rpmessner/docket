## Summary

Tickets: docket-4kb.22

The footer's red stalled number and the Stuck group in Decisions → Work approvals now agree. The footer build had found the footer saying one more than Stuck showed.

```diff
 one definition of "stalled", in core, used by the footer, Work approvals and `docket stalled`
 Work approvals
-  an approved design ticket with no mockup round running: listed under In hand (nobody was working on it)
+  listed under Stuck, as an ordinary row: "No mockup round is running."
-  an approved ticket whose pull request is open with nothing for you to do: not listed at all
+  listed under In hand as "In review", with no link
 footer chip tooltip
-  "See Decisions → Work approvals → Stuck. Idle design tickets may also count here."
+  "See Decisions → Work approvals → Stuck."
```

What `docket stalled` prints is unchanged, so the rule for when a coordinator may stop is unchanged. No layout, control or colour changes; the new Stuck row uses the existing row and is not the red "Needs design approval" box removed in pull request 236.

## Try it

After this is installed: when the footer shows a red "N stalled", open Decisions → Work approvals; the Stuck group has N rows.

## Evidence


Captured: 289473d5d06b29f04be24cf1aa9b6b5695aa513b 36dccaf8790bacaaa3b771d2c8e4b8450b7dc676

No pictures: one row moves between two existing groups.

- **Before**, a window test with 34 made-up approved tickets covering every pickup state: footer 7 stalled, Stuck 6 rows. **After:** 7 and 7; the test checks the same seven ticket numbers on both sides.

| Case | `docket stalled` kind | Footer counts it | Work approvals before → after |
|---|---|---|---|
| Building, mockup round running | building | no | In hand → In hand |
| Design options pending, held on a question, owner step open | asked | no | Waiting on you → Waiting on you |
| Design ticket, no round running | stalled | yes | **In hand → Stuck** |
| Turn ended, build blocked, build error | (each its own kind) | yes | Stuck → Stuck |
| Held on a ticket or on the owner | held | no | In hand → In hand |
| Unclaimed with a free slot, expired rescope | stalled | yes | Stuck → Stuck |
| Pull request open, action for you | in_review | no | Waiting on you → Waiting on you |
| Pull request open, nothing for you | in_review | no | **not listed → In hand, "In review"** |
| Waiting for a slot, blocked by a running ticket | (each its own kind) | no | In hand → In hand |

- `cargo test -p docket-cli --test stalled`: 13 passed, including a new assertion that pins the kind for a design ticket with no round.
- `scripts/gate.sh` exited 0.

**Not verified:** not compared against your real tickets in your window.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Which group two kinds of row appear in. `docket stalled`, holds and approvals are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
