# docket-n0r.3 round 2 report

Branch `feat/docket-n0r.3-settings-merge`. Passing HEAD: `a9bc8d45` (round-2 commits `ea55d542`, `a9bc8d45`). Not pushed.

## 1. The owner's Approve wins (docket-core, `pull/receipt/store/tests.rs`)

- `the_owners_approve_at_the_pinned_head_wins_over_a_settings_wait`: on a followed project where settings say wait (`approve=always` with `src/app.rs`, and `approve=risky` with `Cargo.toml`), the settings alone wait. After the owner's receipt at the pinned head the answer is `Allowed::Owner`, approved.
- `an_owner_approve_for_an_older_head_does_not_turn_a_settings_wait_into_approved`: the owner's receipt is for an older head. The verdict is still a refusal, not approved. It is `Verdict::Stale`, not `Missing`, because `settings_approval` hands back the original reason when settings say wait. No change to `store.rs` was needed.

## 2. verify-merge covers `settings_allowed` (`.agents/skills/verify-merge/verify-merge.py`, `SKILL.md`)

A followed scratch project is built under the harness's temporary HOME, XDG_DATA_HOME and XDG_CONFIG_HOME. It has a skills checkout with a factory policy, a rule copy, saved settings, the `follows` marker and a gh stub. No real project is touched. Seven cases run through Python `require_approval`, the shell wrapper and Pi `check`:

- `followed-allowed` (approve=never): `pull show` gives `settings_allowed`, approved, `approved_at` null. The pinned merge is allowed. A different pin, `--auto` and a bare merge are refused.
- `followed-waits` (approve=always): `pull show` gives `missing`. The guard refuses.
- `followed-moved` (live head differs from the head the settings answer was computed for): not approved. Both pins are refused.
- Each case's `pull show --json` has exactly the six keys.

Result: 79 receipt cases, 0 mismatches. 5 carry cases, 0 mismatches. 7 followed cases, 0 mismatches. Python, shell and Pi all print `settings_allowed: exact`. Final line: `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`. Unit tests: 4 ok. `test_verify_merge.py` is unchanged.

## 3. What a `risky` project does with "Pull requests over 800 lines" ticked

Yes, every pull request waits. The size is always `Fact::Unreadable` today, and an unreadable fact counts as a match so it can never loosen a rule. With `approve=risky`, the size tick on and `size_over=800`, the size risk always hits. Test: `a_risky_project_with_the_size_limit_ticked_waits_on_every_pull_request` (passes; it uses a plain `src/app.rs` change). If the tick is on but `size_over` is not set, there is no hit. Follow-up for t805 to file: read the forge's line count for the pull request, so the size risk can be decided.

## 4. Texts

"No project follows these settings yet" is untouched, left for docket-n0r.10.

## Gates

Run from the main checkout through `hc run --bg` (terminal t85y), at HEAD `a9bc8d45`, and recorded by `closeout.py gate`:

1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
2. `python3 -B -m unittest discover -s .agents/skills/verify-merge`
3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`

Final output (`/var/tmp/docket-n0r.3-settings-merge/gate5.txt`):

```
check_gate docket-n0r.3: ok
gate: slot 1 of 3 after 0s wait
gates feat/docket-n0r.3-settings-merge: ok
```

Text guard: 2539 tests, 0 expectations.

## Discovered work

- Forge line count for the size risk (section 3).
- No change needed in the dotfiles guard or the pi house-guard: both already accept `settings_allowed` at the pinned head.

## Process notes

- The code-review pass was done in-session on the diff, which is tests and harness only. No Critical or Important findings.
- Two Edit calls failed on wrong parameter names and were retried. No other slips.
