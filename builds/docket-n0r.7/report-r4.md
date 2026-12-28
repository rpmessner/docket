# Ticket rules integration, round 4

## What changed

Merged main at `02e88714d4faddf3f32f05234f6a55849075099d` locally in `6d016f3f2ebbc16914d6a36e3c4d125a3033dfe3`. The merge keeps Settings History and ticket rules. The ticket card, preview, CLI rules answer, Go, and merge evaluation now read `Store::effective`, so they use the same stricter values for overlapping settings edits. Main also supplies the `zbus` advisory fix.

The first recorded gate found that the combined CLI dispatcher exceeded the Clippy line limit. `23b63147dc86d5731c32d7cbf66b22254b0e5f88` moves only the ticket-rules route out of that match. The CLI commands and their output are unchanged. Nothing was pushed.

## Evidence

Captured: 02e88714d4faddf3f32f05234f6a55849075099d 23b63147dc86d5731c32d7cbf66b22254b0e5f88

The main checkout's `~/dev/utils/docket/builds/docket-n0r.7/evidence/manifest.json` lists the 12 fresh PNGs. Both binaries use the same scratch ticket, theme, and reader crops. The merge fixture puts real exact-head stage evidence in Docket's cached records ref, not in the visible `builds/` folder. Both merge captures show `Documents` and `None`, with no stray `loop.md` link.

| Capture pair | Difference from the approved mockups |
| --- | --- |
| `none-1600` | Building spinner frame only, before and after. |
| `stricter-1600` | Building spinner frame only, before and after. |
| `looser-1600` | Building spinner frame only, before and after. |
| `both-1600` | Building spinner frame only, before and after. |
| `save-preview-800` | Building spinner frame only, before and after. |
| `merge-answer-1600` | Building spinner frame only, before and after. |

The 76 focused tests passed across the core settings and exception tests, CLI settings tests, and ticket-card test. They include `overlapping_stale_edits_cannot_be_saved_without_a_choice`, `merge_names_the_ticket_exception_and_keeps_protected_changes_waiting`, `ticket_rules_set_show_and_clear_are_scoped_to_one_ticket`, and `card_shows_none_stricter_looser_and_both_in_the_settings_words`. The final native replay saved `approve=never` as a looser owner rule. The human merge answer named the exception and the JSON returned `settings_allowed` at the exact head.

## Try it

```sh
VERIFY_SAVE=1 python3 /var/tmp/docket-n0r.7-ticket-rules/capture.py save-preview merge-answer
```

The script seeds the scratch Harbor project, opens the native window on a private headless compositor, and closes it after the check. Expect `UI save verified via CLI` and `CLI explanation`. There is no preview unit, database, URL, walkthrough JSON, or browser recording. No scratch window was left open.

## Review notes

- **Standards.** Both conflicting routes and the history-aware settings read are preserved. The follow-up dispatch change fixes the Clippy failure in `gate-fail-4.log` without adding a lint exception.
- **Spec.** The approved Option A layout is unchanged. Each before and after pair was compared against the selected mockups. The merge answer names the exception with no extra document row.
- **Risk.** Ticket-rule reads use the existing history-aware settings evaluator. Owner-record paths, storage format, and verdict JSON did not change. The full merge verifier passed. The skipped-review recheck still uses the factory project rule and remains unchanged, as agreed in round 3. Its interaction with ticket exceptions is a separate follow-up.

## Final gate

Passing HEAD: `23b63147dc86d5731c32d7cbf66b22254b0e5f88`. The receipt at `~/dev/utils/docket/builds/docket-n0r.7/gates.json` pins that head and base `02e88714d4faddf3f32f05234f6a55849075099d`.

The following commands ran in order and all exited 0:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

Terminal `t9yh` ended with `gates feat/docket-n0r.7-ticket-rules: ok`. The recorded workspace tests took 917 seconds, and `cargo deny` passed. `docket check` returned no errors. No further build work remains. Publication belongs to the coordinator.

Round terminals: `t9v0`, `t9vf`, `t9vg`, `t9vk`, `t9vm`, `t9yb`, `t9yf`, `t9yh`, `t9yj`. All have exited. No test agents were started.
