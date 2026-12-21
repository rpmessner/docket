## Summary

Tickets: docket-1ph.8
Design: docket-1ph.8 docket-q-c47214c949c64a29 4ab8d6946225d257fcc1c945ea77105ce72a5205c20f26934a029ec81c9d8a17 Review desk as pictured
Visual change: docket-1ph.8/01-design-question: a design question open in the desk, with its pictures and a pick footer of Ask for more evidence, Not now and Confirm pick.
Visual change: docket-1ph.8/02-other-questions: a confirm and a reopened text question, showing its dates and earlier answer.
Visual change: docket-1ph.8/03-owner-step: a Your steps item open in the desk.
Visual change: docket-1ph.8/04-pull-request: a pull request open in the desk, with Approve on Local.
Visual change: docket-1ph.8/05-work-approval: a single Go approval open in the desk.
Visual change: docket-1ph.8/06-switch-queue: switching the queue between kinds.
Visual change: docket-1ph.8/07-history: History opens to answered questions; set-aside questions have their own list.
Visual change: docket-1ph.8/08-empty: the combined queue and the empty desk.

The right-hand panel becomes Review desk: the queue on the left, the open item on the right, so you act without losing your place.

```text
Review desk
  header: queue selector (All decisions | Questions | Pull requests | Your steps | Go approvals | To read)  History
  wide:   queue | open item (reader + its own footer)
  narrow: queue, or the open item with "‹ <queue>" back to the same place
  History: Answered questions | Set aside | Other decisions | Saved | Dismissed
  Set aside: out of Open and its counts, and no Needs you chip
  design pick: choose an option, then Confirm pick (choosing alone writes nothing)
```

Every write (question, step, pull, Go) still goes through its existing guard and receipt. The ticket finder, footer, Far and watched screens and the Results reader are unchanged. The detailed Go and pull queues stay reachable from Review work approvals and Review pull requests.

## Try it

Install the build and open docket: the right-hand panel is Review desk. Open a question, switch the queue with the selector, set something aside with Not now and find it under History → Set aside. At narrow width, open an item and use the back button: you land on the same row.

## Evidence

Captured: 5577bb763e96cd1b3390ed2819405d412f19b763 f57bb01aefbdbc4245137fa3a50554dfe66cb397

Native window captures from the GPUI test harness with the same made-up records on both sides, each sheet at 1198 dark (right pane) and 658 light.

- **Before:** Not now on a question left it under Open with its count; reopening lost the earlier answer; the queue showed a false 0 while pull requests were still loading.
- **After:** those fail first through real window routes and pass; 35 focused desk tests and the full window suite pass. The design test checks that choosing an option can't publish and Confirm pick records the chosen one; the Go and step tests check that writes land in the selected checkout; the pull test pins the approved head.
- **Differs from the pictures:** the desk uses docket's real controls and keeps existing metadata, ticket links, filter chips and Chat (in the reader body, not the footer). It opens with nothing selected. All decisions keeps To read as a separate group below actionable work. The design fixture has two picture changes, so the narrow reader scrolls to the options. History keeps its search filters and project chooser. A healthy pull shows Send back disabled with its reason. Narrow captures keep the Tickets and Decisions switch.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at f57bb01a on base 5577bb76.
- **Not verified:** a system screen reader; your real data.

## Merge Danger

**Door:** two-way

**Blast Radius:** right-hand panel

The whole decisions panel changes; permission and storage paths don't. Questions parked until this lands (c9s.3, c9s.4, xg4.39, xg4.42, xg4.43, gi0) can be asked again afterwards.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
