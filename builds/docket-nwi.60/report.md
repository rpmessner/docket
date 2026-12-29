## Summary

The slot history stops growing by tens of megabytes a day. The collision writer now logs a line only when something a replay or a reader cares about changes, and stores blockers as sources only. This is the owner's option C+ (docket-q-bcfbac891d255831). Logging only: slot decisions, holds and replay results are unchanged.

A collision line is written when:
- a field a replay reads changes: target, footprint, confirmed overlaps, handed-off head; or
- the verdict's kind, start permission, missing evidence or set of blocking sources changes (heads and paths moving alone do not count); or
- the pull roster has been missing for 5 minutes or more, logged once.

A pull roster missing for less than 5 minutes is not a change. The writer compares against the last real verdict. It takes the spell's start from the newest roster mark in the history, which counts for `ROSTER_FOR` (5 minutes). The spell is brief while `now − mark.at < 2 × ROSTER_FOR`. If no mark exists the spell is logged at once. The first observation for a ticket is always written, since a replay needs a latest observation.

Blockers in a written line carry the source only: no head, no paths. Existing lines are never rewritten, and the schema is unchanged, so older readers still parse the new lines.

## Evidence

Measured on a copy of the last 19.5k live history lines (`wait-history.jsonl`, 229,612 lines in all). The copy is deleted. It holds 15,861 `collision` lines carrying an observation.

| | lines | bytes |
| --- | ---: | ---: |
| before | 15,861 | 35.4 MB |
| after (same events, Python replay of the rule) | 2,107 | 3.7 MB |

That is 89.5% less. Before the change, 96% of those lines differed from the same ticket's previous line only in the verdict or roster time. About 6.5k were `exact_overlap` ↔ `unavailable_roster` flips; the rest were blocker set and head churn.

Rust test measurement on a synthetic story with the real writer: 46 collision lines and 324,690 bytes before, 5 lines and 7,317 bytes after. The story has 40 head-churn rounds, 8 brief roster flaps, a footprint growth and a 16-minute roster outage.

Tests added in `crates/docket-core/src/slots/reading/collision_writes.rs`:
- `a_replay_reads_the_same_from_the_smaller_history`: histories from the old and new writer give the same latest and before-`startable` observations, `collision_past`, record state, grant, place, holds and starts.
- `sibling_head_moves_and_brief_roster_flaps_write_far_less`.
- `an_unavailable_roster_is_logged_once_and_only_after_five_minutes`.
- `a_brief_unavailable_spell_between_two_equal_verdicts_writes_nothing`.
- `a_verdict_after_a_logged_outage_is_logged`.
- `a_new_blocking_source_or_kind_is_logged_but_new_heads_are_not`.
- `a_written_verdict_keeps_sources_only_and_its_start_permission`.

Checks run, all passing:
- `verify-slots` script: exit 0.
- `verify-collisions` script (exhaustive): 14 passed after the repin below.
- `cargo test -p docket-cli --test slots`: 110 passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Final gate, from the main checkout, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` via `closeout.py gate docket-nwi.60`: `gates fix/docket-nwi.60-collision-writes: ok` at HEAD `8d4bc308`.

Commits: `762f4044` (writer, tests), `7c91858c` (repinned model counts), `8d4bc308` (clippy).

## Merge Danger

Low to medium.
- **Format:** no new fields or variants. A new line is an ordinary `collision` line with a smaller verdict.
- **Replay and grants:** lines are only appended. Grant ids on existing lines cannot shift. Only non-enforced grants without a stored id derive their id from the line index, and only for lines written after this change.
- **Known loss:** history lines no longer carry blocker heads or paths, or a verdict change that only moves sources' heads or paths. That is less than collision.md decision 7 ("measure first") asks for during the pilot, which runs to 2026-12-27. Each blocker's source, the kind, the start permission and the missing evidence are still logged. An enforced wait also logs its full verdict as a hold line, and I didn't change that path. Brief roster outages (under 5 minutes) are not logged either.
- **Shared files:** `slots/reading.rs` is also touched by docket-nwi.57 (`fix/docket-nwi.57-history-read`, not merged when I started; I based on `main`). My edits there are `collision_changes`, a new `brief_spell` helper, the call site and one `mod` line. A merge conflict would be small. docket-nwi.59's `crates/docket-cli/src/slots.rs` is untouched.

Tests I changed:
- `crates/docket-cli/tests/slots.rs`:
  - In `a_retired_design_releases_its_claim_when_the_build_is_gone` and `the_build_after_a_design_pick_also_releases_retired_rivals`, the logged verdict is now compared with `compacted()` of the wait, since the history keeps blockers as sources only.
  - In `a_new_pr_head_changes_the_observation_without_revoking_the_grant`, the last step asserted `UnavailableRoster` right after the roster file was removed. It now asserts the last real verdict, `Clear`, stays, because a missing roster under 5 minutes is not logged.
- `crates/docket-core/src/slots/reading/collision_model.rs` and `.agents/skills/verify-collisions/SKILL.md`: the pinned state and step counts of seven searches moved, because fewer logged observations give fewer distinct histories (for example `a_forge_outage_releases_nothing` went 39,912 / 223,426 → 23,926 / 133,788). No invariant failed, and every required milestone is still reached.

## Review notes

**Standards:** follows the repo's rules, with no new dependency and no abstraction beyond two small methods (`CollisionVerdict::same_logged`, `roster_only_missing`) and `compacted`. The new test module has one `#![allow(...)]` with a reason, for arithmetic and prints in a fixture. Fixed: clippy's `arithmetic_side_effects` on `ROSTER_FOR * 2` (now `saturating_sub`).

**Spec (docket-nwi.60 and the owner's C+ answer):**
- Met: far fewer lines and bytes, measured before and after.
- Met: replay equivalence test.
- Met: 5-minute unavailable rule test.
- Met: known loss named above.

**Risk:**
- Persistence and wire: no change, as above.
- The 5-minute rule derives its spell start from the newest roster mark in the history, because an unlogged spell leaves no line to date it. A mark refreshed by another ticket's read ends the spell for all tickets on that target, which matches the roster's real freshness.
- With no roster mark at all, an unavailable verdict is logged at once.
- Concurrency: the writer is still called under the machine lock, and `previous_rosters` is the same history read the slot decision uses.

**Unverified:**
- The live before/after numbers come from replaying the rule in Python over the sample, not by running the Rust writer against the live Herdr and forge. The synthetic Rust story is the end-to-end writer check.
- The "a day of normal builds" growth has not been observed on a running machine. After this lands, compare `wait-history.jsonl` growth against about 15 MB per 2.5 hours.
- docket-nwi.57's thinner and checkpoint were not run against histories from the new writer. The new lines are plain observations, which its thinner already handles.

Scratch copies of the history and logs were in the session scratchpad and are deleted. No child terminals were started other than the gate and test terminals (`t7t9`, `t7tc`), both exited.
