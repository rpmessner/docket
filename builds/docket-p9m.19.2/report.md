# docket-p9m.19.2 — Collision-checked slot claims

## Changed

- Both rank passes skip blocked jobs without spending capacity. Each accepted grant reserves its exact paths before the next candidate is checked, and the pin is appended to the wait journal under the existing slot lock. Forge and Git collision snapshots are prepared before that lock. `docket capacity` names the blockers and paths, and distinguishes grants from launches awaiting a matching turn.
- A grant can be redeemed once. A changed scope or target, new overlap, or unavailable roster invalidates an unused grant without a lapse. An uncertain launch retains the slot and claim; proved no-start releases only the unused reservation. A stopped build frees its slot but keeps unpublished paths until confirmed PR handoff or settlement. The lifecycle table and pinned diagram/matrix describe those transitions.
- `collision_enforce` is a machine-local list of ticket prefixes, empty by default. No live config was changed. No changes to the window, tickets, holds, Dispatch, or merge verdict/policy.

## Evidence

**RED:** `cargo test -p docket-cli --no-default-features --locked --test slots overlapping_candidates_cannot_take_two_slots_from_concurrent_readers` (`t4qt`) granted two overlapping jobs instead of the leading job and the disjoint job. `… --test slots only_one_launcher` (`t4r4`) found no redemption identity on an enforced grant.

**GREEN:** `cargo test -p docket-cli -p docket-core --no-default-features --locked --test slots --test slot_history --test slot_lifecycle --test collision --test slots_replay` passed in `t4t1`: 52 CLI slot, 24 history, 3 lifecycle, 4 collision, 17 rank, and 2 replay tests. The CLI fixtures cover both races; exact/unknown waits; changed path, target, roster and newly overlapping PR; no-start recovery versus uncertainty; checked self starts; inactive finishing turns one at a time; and idle/working/stopped-to-PR accounting. `collision_evidence_does_not_change_actual_grants` reuses p9m.19.1’s fixture: with enforcement off, the overlapping draft and case-distinct path produce exactly the same `next` and granted tickets, in the same order, as the empty-roster control. The workspace gate also ran the unchanged merge-verdict tests.

`docket check` in the main checkout returned valid with no errors and existing ticket/work-branch warnings. `git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD` passed.

## Review notes

- **Standards:** State transitions and effects stay in the slot machine. Split admission selection, slot accounting and CLI adapters where the gate found oversized functions; pinned the full transition matrix and diagram. The first workspace gate found two catalog requirements (examples and route coverage); the second found the parser fixture’s line limit. Both were corrected and the 18 CLI unit tests and deny-warnings lint passed in `t4tc`.
- **Spec:** Verified each ticket check at the CLI seam, with no dependence on live-project enforcement. No open Critical or Important findings. Dispatch’s production hookup, formal verification, and the pilot are separate slices.
- **Risk:** Level-4 evidence: concurrent processes exercised the real CLI against real temporary Git repositories and a shared wait-history lock. One overlapping claim and one redemption won; a disjoint job used the other slot. The same fixture family verified that uncertainty cannot free unpublished paths, and handoff swaps the blocker from build to PR without a free read. Live Herdr/GitHub launch and recovery were not exercised. Do not enable enforcement until Dispatch consumes this contract and all readers support the new journal events. If matching start evidence is lost, the launch remains reserved rather than guessing from absence.

## Proposal for Dispatch

1. Keep the legacy flow when a grant has no `admission`. For an enforced grant, run `docket slot redeem TICKET JOB GRANT_ID --json` using exactly the grant’s `job` and `admission.id`. Start only on success, from the returned `launch.admission.tip`, and carry `docket.launch=<id>` on the new Herdr terminal or the existing terminal before starting a finishing turn. Use `--self` on the same redeem command for checked self starts; that response returns the refreshed pin as `admission` and records the start itself.
2. On an ambiguous interruption reconcile that same identity via `capacity --json` (`launching`) and matching Herdr turn evidence. Do not spawn again. Run `docket slot launch-failed TICKET ID` only when the launcher can prove no start occurred and none can still occur. Treat a missing terminal or a transport timeout as uncertainty, not proof.

## Try it

No live preview or browser walkthrough: the only presentation change is the coordinator CLI. In this worktree run `cargo test -p docket-cli --no-default-features --locked --test slots overlapping_candidates_cannot_take_two_slots_from_concurrent_readers`. It uses an isolated machine config with `collision_enforce = ["docket"]`, races two CLI reads, and asserts only the highest-ranked overlap and the disjoint job get slots.

## Final gate

Commits: `ab5d8597434f4aaa5730639889f634c307f698b4` (admission lifecycle), `b73691325b646cd73d067665757310c0a4bb269f` (catalog help and route coverage), `4a4d1cb6f2604410c50f746301922071970a1261` (parser fixture). The cached integration tip still matched the brief base `40833877aa09603d4933ec455ff2bb578aa23583`; no tip merge was needed.

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.2 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 at `4a4d1cb6f2604410c50f746301922071970a1261` against the integration tip. Gate terminal `t4td` exited 0:

```text
check_gate docket-p9m.19.2: ok
gates feat/docket-p9m.19.2-claims: ok
```

Earlier gate terminals `t4t2` and `t4tb` exited at the catalog tests and parser-fixture lint respectively (`gate-fail-1.log`, `gate-fail-2.log`). All command terminals have exited. No interactive test sessions or scratch windows were started. Publication belongs to the coordinator.
