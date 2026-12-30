# Do first on a ticket

Built option B on `feat/docket-8xg.2-do-first` (`89988088`). The ticket reader shows **Do first** or **First: 2 of 3**. The preview shows the two neighboring choices across projects. Move or remove a choice, or resume directly paused work by adding it, with Undo. Approval stays separate. The owner CLI is `docket first <id> (add|earlier|later|remove) --owner`.

The shared slot order is begun work, then First and its transitive blockers, then P0 and the existing tiers. Projects keep their guaranteed slot and limits. New paused work cannot start.

**Try it:** Build with `cargo build -p docket-cli --locked`, then open `target/debug/docket ui` with scratch projects. On an approved blocked ticket, choose **Do first**, open its position, move it, and choose **Undo**. On an undecided ticket, **Approval → Do first** leaves it undecided.

**Verified:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 with `DOCKET_CAPACITY_EXHAUSTIVE=1`. The CLI test gives the next shared slot to a cross-project blocker of a blocker ahead of unrelated P0, while another project keeps its guarantee. The empty-list replay still matches its pinned results. Private Sway verified keyboard focus return, Undo, permission failure and retry, and the link to a foreign blocker’s approval. `docket check` reported no errors.

**Pictures:** [Six matched pairs](evidence/manifest.json), captured at 1600 × 900 in light mode with made-up projects. No scratch window remains open.

Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 8998808892824956bdeb56d2cb916bacfd931b2c

**Limit:** Ordinary write failure rollback was checked. Abrupt process loss between the First and Pause writes was not tested. No push or merge.
