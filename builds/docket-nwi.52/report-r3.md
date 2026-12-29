# docket-nwi.52 report, round 3 (merge of main with #595)

Head: `150adb97` on `fix/docket-nwi.52-turn-zero-idle`, merge of cached `origin/main` (it contains "Merge pull request #595") into `abd9b73d`. Not pushed.

## What I did
1. Merged `origin/main` with `--no-ff` and the brief's title. Two conflicts, and I resolved both by hand.
2. `crates/docket-core/src/slots/reading/capacity_model.rs`, `finishing_rounds_and_self_builds`:
   - I kept my `search(Bounds{..})` call style. `search` asserts the bound itself, and the round-2 branch dropped the old `assert!(..overflow.is_none())` wrapper.
   - I took nwi.53's `required` list: `FixRoundSent`, `SelfRoundInReview`, `WaitingAskWithdrawn`, `GrantedAskWithdrawn`, `ActiveWithdrawalRefused`.
   - Every other test is mine: `bare_then_idle_keeps_a_redeemed_slot`, `three_tickets_two_slots` with `Enable::Bare`, and the rest.
3. `.agents/skills/verify-slots/SKILL.md`:
   - The search table keeps my renamed `bare_then_idle_keeps_a_redeemed_slot` row.
   - The `finishing_rounds_and_self_builds` row takes nwi.53's wording, with the counts re-measured.
   - Nwi.53's Withdrawal bullet and my "Startup regression" section both stay.
4. `reading.rs`, `lifecycle.rs` and `history.rs` auto-merged cleanly. I checked them by running the model rather than only reading them. The model enables both Bare and Finishing/withdraw behaviours in its searches, and the capacity bound holds, so a withdrawn ask and a startup reservation neither double-count nor free each other's slot. The bound holds at each transition. `Line::OwnerPaused` and my startup state sit side by side in replay without interfering.

## Model state counts (current)
| Search | States / transitions |
| --- | ---: |
| `two_readers_one_slot` | 190 / 800 |
| `lapsed_grants_and_failed_launches` | 70,032 / 464,796 |
| `three_tickets_two_slots` | 5,088 / 25,964 |
| `finishing_rounds_and_self_builds` | 994 / 7,730 |
| `bare_then_idle_keeps_a_redeemed_slot` | 202 / 882 |

The bound is the same everywhere: with a fixed total of 1 (2 in `three_tickets_two_slots`), held grants + launches + startups + selves + working never exceed the total. The `finishing_rounds_and_self_builds` row now matches nwi.53's 994 / 7,730 because withdraw adds no new state to my startup path.

## Evidence
- Focused slot tests: `cargo test -p docket-core slots`, 42 passed.
- `verify-slots.sh`: 5 model searches and 4 `slot_lock` tests pass, including `startup_idle_keeps_the_redeemed_slot` and `idle_after_working_frees_the_slot`.
- `verify-collisions.sh`: 15 passed, 410,204 states in the largest search.
- Final gate (`closeout.py gate`, run once from the main checkout with both the `verify-slots` and `scripts/gate.sh` commands): `gates fix/docket-nwi.52-turn-zero-idle: ok`. Both gates passed at `150adb97`, and the exit code is 0.

## Test names (from earlier rounds, unchanged)
- Red-turned-green: `startup_idle_keeps_the_redeemed_slot` (slot_lock.rs), `bare_then_idle_keeps_a_redeemed_slot` (model, was `known_gap_...`), `three_tickets_two_slots`.
- Converse guard: `idle_after_working_frees_the_slot`.

## Fix (round 2, unchanged)
`turn_evidence` and `event` in the slot reader treat a startup terminal's idle before its first work as `Startup`/`StillStarting`, not as a stop. The reservation is held, the launch continues on the first working turn, and an owner stop frees a slot still in startup. A build that really worked and then went idle still frees its slot. Grant IDs, expiry and redemption are unchanged.

## Review notes
- Standards: no new abstractions. The merge resolution is mechanical and the docs match the measured counts.
- Spec: nwi.52's sequence holds its bound, and a worked-then-idle build frees its slot.
- Risk: nwi.53's withdrawal and my startup reservation share replay state. The model checks it exhaustively within the bounds above. I did not read the three auto-merged files line by line, only through the search.
- Unverified: the interaction outside the model's bounds (more than one terminal per ticket, restart/restore).

Gate commands recorded: `verify-slots.sh` and `scripts/gate.sh` (see above). Passing HEAD `150adb97bd5a22aceda4928fa07e94e0f2355852`.
Terminals I started: t7zm (collisions), t7zq (gate).
