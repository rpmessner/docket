## Summary
- An open Go ticket whose loop ends in `retire` (stage `end`) now ranks as startable work and gets a `new` grant when a slot is free. Before, a stale finishing job (`fix_round`/`resume`) in the wait history needed an explicit ask that never came, so the ticket sat under `excluded.unclaimed`.
- Stage `end` is not meant to exclude an open ticket (other tests already rank a re-prepared retire as `new`), so no question was needed. A closed ticket still stays out.
- Change: `LoopRecord::retired()` (new, public; `retiring()` now uses it) and `retired_builds()` in `crates/docket-cli/src/slots.rs`, which adds retired tickets with no terminal to the `done` set in `RankInput::new`. The existing Finished → Done → first-join path then re-queues them as `new`.
- The hold refusal ("This hold is a slot wait") is unchanged: the ticket now queues, so no hold is needed.

## Evidence
- New test `an_open_go_ticket_left_at_stage_end_by_retire_keep_gets_a_grant` (crates/docket-cli/tests/slots.rs): new build, then fix round, finished and gone, loop at `end` after `retire --keep`. Before the fix: no grant, `unclaimed 1`. After: granted as `new`.
- `cargo test -p docket-cli --test slots`: 108 pass. Clippy workspace clean, fmt clean.
- verify-slots script: all 5 capacity searches and the 3 lock tests pass, with state counts unchanged (190, 70,032, 3,884, 820, 358). The seeded-check mutations were not re-run, because no production seam they cover changed.
- Final gate (`closeout.py gate`, scripts/gate.sh): exit 0, "gates fix/docket-nwi.55-end-stage-slot: ok". HEAD 252af9848b152a1dde7eaa2dcb024e66bc4b7a39.

## Merge Danger
- Shared slot queue for every repo: the new set only moves a ticket to `done` when its loop's last stage move is `retire` and no terminal has the ticket. A later `prepare` stage (re-launch) makes it not retired, so existing re-launch paths are unchanged.
- An unreadable loop file names no retired ticket.

## Review notes
- Standards: logic stays in the existing helper seam; `RankInput::new` stays within the clippy line limit.
- Spec: the ticket's CLI test is covered. The test for the second path (hold refusal text) was not needed.
- Risk: no persistence or wire format change; `retired()` is a new public method.
- Unverified: docket-c9s.6 (the coordinator's second example) is a different shape. Its `loop.md` last stage is `design` with a `Retiring design tip` line and no `end` move, so this fix does not cover it. Discovered work for the coordinator to file: a design round whose retire stopped after writing the tip, with no `end` stage, still never gets a slot ask.
- Nothing was changed on docket-c9s.6 (read only).
