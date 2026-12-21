## Summary

Tickets: docket-nwi.28
Design: None: nothing a user sees changes.

When you mark a ticket urgent (P0), its build takes the next free slot instead of queueing behind everything already waiting. And a design-labelled ticket whose look you've already specified queues as ordinary work, not a design round.

```diff
 rank (shared queue, and a project's choice for its own guaranteed slot)
+  P0 jobs first, any project, any job kind
   then today's order, unchanged (also within the P0 group)
 another project reclaiming its own guaranteed slot still goes before a P0
 job kind for a design-labelled ticket
-  design_round
+  Visual change: Specified -> new
+  an unstarted design-round wait or unused grant rejoins as new on the next read
+  a round that already started stays a design round
```

## Evidence

- **Before:** with a full queue, the first shared opening went to `s2`, a non-P0 fix round, instead of `f1`, P0 new work. A specified ticket with a leftover `design` label, as a fresh entry and as an old wait, got `design_round`.
- **After:** `f1` takes the first shared opening. With the added P0 removed, every other grant comes out in exactly the control's order, and the same holds with every job set to P0. In the reclaim fixture, skills takes its own slot first and the P0 takes the next opening. Real CLI reads on temporary repositories grant `new` for fresh entries, old waits and unused grants. A worker seen starting stays a design round, and open or set-aside picks still block pickup.
- Historical replay: three grant times change, all because of P0, and nothing else.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at ba7deb98 on base 40833877.
- **Not verified:** a live launch, and a combined run with #471. Both change `rank.rs` and `reading.rs`; P0 sorts before #471's admission check, so a collision-blocked P0 still waits.
- **Who can mark P0:** anyone who can write a ticket, agents included (`docket update ID --priority 0`). Owner-only P0 is policy, not enforced.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-order

One ranking rule, plus the job kind for specified designs; slot counts, holds and guarantees are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
