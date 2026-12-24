---
name: verify-collisions
description: Check collision-enforced build slots when changing admission, path claims, grant revalidation, slot redeem or launch-failed, pull request handoff, or how Git and forge evidence reach the slot read.
---

# Verify collision grants and handoff

With collision enforcement on, docket never lets a ticket hold a grant, a launch or a granted build while another ticket that edits the same non-record file on the same target has work in flight: a grant, a launch, a build, uncommitted edits, unpublished commits, an open pull request, or a merged one the target tip does not contain yet. This holds through the stopped-build → pull request handoff, with no gap. A launcher redeems only the live grant it was given, once. If any of these break, two builds edit one file at once and one of them comes back as a conflict send-back, the thing docs/specs/collision.md exists to prevent. Spec: [collision.md](../../../docs/specs/collision.md) decisions 3, 4 and 6 and its lifecycle table; ticket docket-p9m.19.3.

## Run

From the repository root, with mise Rust and the locked dependencies cached:

```sh
timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
```

About 4–5 minutes after the release build, most of it in `a_disjoint_third_ticket_shares_the_machine`. Tested with Rust 1.100. `scripts/gate.sh` runs the smallest search (`two_tickets_one_shared_path_without_discards`, ~6 s in debug) through the normal workspace tests; the rest return early unless `DOCKET_COLLISION_EXHAUSTIVE=1`, which the script sets. There is no separate model checker: the search is Rust tests in `crates/docket-core/src/slots/reading/collision_model.rs`.

## What is checked

A breadth-first search over every order of steps in a small machine. Every read, `docket slot redeem` and `docket slot launch-failed` is a call to the real `read_with_collisions` with `enforce: true`, and every job state comes from the real `replay`. So admission (`CollisionInput::evaluate`, `AdmissionGrant::checked` and `recheck`), claims (`claims`, `pull_claims`, `retain_unresolved_targets`, `score`, `handoff_head`), revalidation, the ranker's in-read claim (`AdmissionRank::offer_checked`), the lifecycle table, redemption (`act`, `prepare_redemption`, `proves_launch`) and launch failure (`verify_failed_launch`, `launch_blocker`) are the code under test, not a copy.

The world is modelled: per ticket, a Herdr terminal (none, working, stopped, labelled `docket.launch=<grant>`), a worktree (none, dirty, committed, retired with no branch) and a pull request (none, open, merged, landed in the tip, closed unmerged); the forge up or down; the target tip; the clock; launchers that read a grant ID and later redeem it or report `launch-failed`; and readers (the window and `docket capacity`). The harness's `git()` and `pulls()` build the `GitSnapshot` that `collision::snapshot` would read, and `sight()` sorts tickets into `Seen` as `docket-cli`'s `rank` does. Those are hand mirrors; see the maintenance table.

A closed or recorded-retiring build releases its started claim only once its checkout, live terminal, and retained pull are gone, and for a recorded-retiring ticket its branch too. A closed ticket's bare local branch (no worktree, no open pull; e.g. a pull closed unmerged) no longer holds the claim; the directed CLI tests `a_closed_ticket_with_a_leftover_unmerged_branch_stops_blocking` and `a_closed_ticket_whose_leftover_branch_has_an_open_pull_still_blocks` pin it. The Git reading carries the journal length from before Git inspection; it cannot release a later start. `an_old_retire_cannot_release_a_newer_start` checks that race as a directed trace through the real reader, outside the one-build search bounds.

After every step:

- **Exclusion** (`shared_path`): no ticket in `Granted`, `Launching`, or granted `Starting`/`Running` while another ticket whose edits share a path outside `tickets/` and `builds/` is in flight (world truth, `in_flight`). This one property covers both "no two active same-target grants for one path" and "no gap at handoff".
- **Redemption** (`bad_redemption`): a `redeemed` line names the job's live reservation from before the step, matches the grant ID the launcher held, and appears once; no grant ID is issued twice.

`withdrawing_a_finishing_grant_releases_only_its_reservation` checks that withdrawal frees the slot without clearing a prior started claim, even when Git has not seen the edits. This is a directed trace, outside the exhaustive `New`-job bounds.

The disjoint-third fixture shares a ticket file with both other builds without sharing a collision path. The directed `a_records_pull_leaves_an_unknown_footprint_eligible` trace checks admission next to an open records-only PR. Milestones each search must reach, so a pass is not vacuous: the second overlapping ticket granted after the first lands (`GrantAfterLanding`) or is discarded (`GrantAfterDiscard`), a second redeem refused, an accepted `launch-failed`, and two disjoint tickets granted together. The projection that merges states (`key`, `world_key`) is audited: every 25th merge (every 5th in the gate copy) steps both histories through every step and requires the same lines and keys.

### Bounds

| Test | Machine | States, steps |
| --- | --- | --- |
| `two_tickets_one_shared_path_without_discards` (gate) | 2 tickets on `shared.rs`, total 2 | 2,642, 12,547 |
| `two_tickets_one_shared_path` | + unmerged closes and discards | 7,063, 32,515 |
| `a_disjoint_third_ticket_shares_the_machine` | + a third ticket on `other.rs` that only builds | 410,204, 2,718,835 |
| `an_unknown_footprint_serializes` | a prose-only Touches ranks first and claims unknown; a second ticket edits the same file | 8,691, 39,861 |
| `a_forge_outage_releases_nothing` | `gh pr list` fails and recovers at any step | 23,926, 133,788 |
| `a_reader_with_older_evidence` | one `docket capacity` reads Git and the forge, then takes the lock any number of steps later | 160,283, 842,202 |
| `grants_lapse_and_rosters_age` | 5-minute clock steps; grants lapse, rosters age | 88,575, 584,707 |
| `a_late_launch_failure_needs_fresh_evidence` | launchers may report failure after their terminal ran; the search requires refusal after edits | 4,737, 27,719 fresh; 108,397, 719,981 with a slow reader |

A pass says nothing beyond these: one project and target, at most three tickets, two slots, one build per ticket, `New` jobs only (no fix rounds, resumes, step-ups, `--self`, design rounds, or the inactive-sibling finishing exception), no retargets, no cross-repo or external pull requests, no ticket holds, one terminal per ticket. Not run: `collision/git.rs` (worktree and forge reading), `intent` parsing, the CLI lock (`Machine::read_with`), and record-only mode. Those have their own tests in `crates/docket-core/tests/collision.rs` and `crates/docket-cli/tests/slots.rs`.

### Known gaps the check pins

None remain. Both gaps the check once pinned are fixed and now required: an unknown footprint alone is granted (docket-p9m.19.10), and a late `launch-failed` after edits keeps the claim (docket-p9m.19.11). A new gap goes here, asserted so its fix is noticed; do not change the properties to absorb one without the owner's decision.

If an assertion fails with `update the known gaps`, the gap was closed: confirm with the trace, require the property in that test, and move the entry out of this list.

## Read the result

A failure prints the property, then the shortest path to it in docket's words, with the history lines each read logged (`#N` is a grant ID):

```
a grant shares a path with work in flight:
docket-2 holds a grant while docket-1 has uncommitted edits, and both edit ["shared.rs"]
1. the coordinator runs docket capacity (Git and forge read, then the lock)
   logs: Startable docket-1, ..., Granted docket-1 #5 (clear), Collision docket-2 (overlaps docket-1)
...
7. the coordinator runs docket capacity (Git and forge read, then the lock)
   logs: Started docket-1 #5 (clear), Freed docket-1, Granted docket-2 #11 (clear)
```

- `a grant shares a path with work in flight` or `a grant was redeemed twice or out of turn`: replay the path against `in_flight`, `git()` and `sight()`. If each step is something the real machine can do, it is a bug in docket: stop and report it in those steps; do not relax `shared_path`, `bad_redemption` or the step list to pass. If a step is impossible in the product (a launcher behaviour Dispatch never has, a worktree state Git cannot show), or `in_flight` disagrees with the spec (as a clean worktree at a closed pull request's head did, decision 4), it is a modelling error: fix the harness and say why in the commit.
- `never reached ...: the check is vacuous`: the property may still hold, but the search no longer exercises it. Find which step stopped being enabled.
- `the search reached a different set of states`: expected after an intended change to admission, claims or the lifecycle; explain it, then update the pinned counts here and in the test. Unexpected otherwise.
- `the projection merges histories that act differently`: a fault in `key`, not in docket. Add what differed to the key.
- `the search stopped at its state limit`: not a pass. Shrink the bound or raise `limit`, and record the new size here.
- A compile error, a missing tool or a timeout is blocked, not a pass.

## Review and maintain

Sync: `55b1b39a69c76835d2183edd9acc6d1a406de80d`. Diff these paths from sync before trusting a pass:

| Path | Correspondence to check |
| --- | --- |
| `crates/docket-core/src/slots/reading.rs` | `read_with_collisions` is the entry every collision reader and `slot redeem`/`launch-failed` uses. Exercised, not copied: `revalidate`, `act`, `prepare_redemption`, `verify_failed_launch`, `claims`, `released_claims`, `score`, `handoff_head`, `collision_past`, `current_rosters`, `offer_checked`, `replay`, `apply`. `key` reads `Record` fields, `collision_past` and the last enforced wait reasons. A pickup-only wait marker must not supply admission evidence. For any prepared retirement `key` keeps whether the last start is newer than that read. |
| `crates/docket-core/src/slots/admission.rs`, `collision.rs`, `lifecycle.rs` | Exercised. A new verdict, `Missing` kind, state or event needs a place in `in_flight`, `holds_grant`, `verdict_words` or `key`. |
| `crates/docket-core/src/slots/collision/git.rs` | Mirrored by hand in the harness's `git()` and `pulls()`: `BuildFiles` (footprint, head, `clean`, `handed_off` = clean and published or landed, per-checkout clean HEAD and base for `launch-failed`), retirements (no checkout or open pull; a recorded-retiring ticket also no local branch; ticket closed or retire recorded), `reconcile` (open rows kept; a merge kept until the tip contains it; a confirmed close dropped), pull claims (`owners` from the branch, `active: false`). The model has local objects for every pin; `ticket.edited()` is the complete path set regardless of source. The CLI capacity fixtures cover the open-list fallback when those objects are missing, including unreadable file evidence. Compare line by line. |
| `crates/docket-cli/src/slots.rs`, `slots/poll.rs` | `read_with` pins Git and forge evidence to the unlocked journal length; the actual rank reads history under the lock. `a_reader_with_older_evidence` models that gap. `rank` sorts pickups into `Seen`; the harness's `sight()` mirrors it. |
| `crates/docket-core/src/herdr.rs` | `live_build_turns`, `proves_launch`, `changed_since`: what the `docket.launch` label proves. The harness builds terminals from `hc get` JSON, so these run for real. |

1. Decide whether the change touches a row above. If not, the check does not apply.
2. Run the command. For a change meant to alter collision behaviour, update `steps`, `git()`, `sight()`, `in_flight` or the bounds to match. Keep `shared_path` and `bad_redemption` as they are unless the owner changed the property. Then update the pinned counts and this file's tables.
3. Run the seeded-bug check below once after any change to the harness.
4. Move the sync SHA only after confirming each row still describes the code at the new commit. Use `/maintain-formal-verification-skill` after unchecked changes to the covered paths.

### Seeded-bug check

In disposable scratch edits to `reading.rs`, one at a time, with the same command:

- In `AdmissionRank::offer_checked`, replace `self.claims.push(Claim { .. })` with `drop(Claim { .. })`. Expect the exclusion search to report two overlapping grants on the first read, and `an_unknown_grant_blocks_a_disjoint_candidate_in_the_same_read` to report two grants instead of one.
- In `claims`, change `if active || !transferred` to `if active || transferred`. Expect `docket-2 holds a grant while docket-1 has uncommitted edits` after 7 steps: the stopped build's claim is dropped before its handoff.
- In `act`, change `.filter(|pin| pin.id == id && record.job == job)` to `.filter(|_pin| record.job == job)`. Expect `a launcher holding grant Some(5) for docket-1 redeemed grant Some(14)` after 8 steps.

A compile error does not count. Restore each edit, confirm `git diff` shows no product change, and rerun until the command exits 0.
