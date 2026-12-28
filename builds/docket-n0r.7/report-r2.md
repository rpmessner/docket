# Ticket rules build report

## What changed

- Projects that follow settings show **Ticket rules** on the ticket page. The card compares project and ticket values using the Settings labels and names the role that set each rule.
- `docket ticket-rules set`, `show`, and `clear` use one record per ticket. Agents can tighten a rule. Loosening and clearing require the owner. Both directions live under the existing guarded `$XDG_DATA_HOME/docket/settings/projects/<project>/ticket-rules/` folder, not in ticket Markdown. This keeps the role and the existing stricter value protected from direct edits. These records are local to the machine in this build.
- The merge judge applies an owner exception after comparing the build's saved rules with the current project rules. It still requires the existing evidence and safeguards. The merge card and human `docket pull show` name a deciding exception. The merge guard still receives the existing `settings_allowed` reason and the same JSON keys.

## Evidence

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 b160e80ccd6fd8ac461edb70c5f8dd1ba5d78782

`~/dev/utils/docket/builds/docket-n0r.7/evidence/manifest.json` lists all 12 PNGs. The before binary came from the brief's cached `origin/main`. Each pair uses the same fixture and theme on a private headless compositor. The 1600 px readers crop to 710 × 684; the 800 px reader crops to 788 × 620.

| Change | Differences from the pinned mockup |
| --- | --- |
| `none-1600` | Only the Building spinner frame, before and after. |
| `stricter-1600` | Only the Building spinner frame, before and after. |
| `looser-1600` | Only the Building spinner frame, before and after. |
| `both-1600` | Only the Building spinner frame, before and after. |
| `save-preview-800` | Only the Building spinner frame, before and after. |
| `merge-answer-1600` | The spinner frame and the real fixture's `Documents (1)` and `loop.md` replace `Documents` and `None` in both captures. That link moves the divider and the write-up below it. The rules and merge cards match the mockup pixel for pixel. |

The native save worked by mouse and by Tab, Tab, Tab, Enter from the preview. The CLI then read the stored rule as `approve=never`, `looser`, `owner`. On the synthetic pull, `pull show` named the exception in human output and returned `settings_allowed` for the exact head in JSON.

The test-first checks failed before their implementations and passed after:

- `only_the_owner_can_make_approve_looser`
- `owner_approve_exception_applies_to_a_running_build_and_agent_review_is_stricter`
- `merge_names_the_ticket_exception_and_keeps_protected_changes_waiting`
- `ticket_rules_set_show_and_clear_are_scoped_to_one_ticket`
- `card_shows_none_stricter_looser_and_both_in_the_settings_words`

`stale_preview_cannot_overwrite_a_saved_exception` and `agents_cannot_clear_a_ticket_exception` also passed. A full workspace sweep passed 2,593 tests. The focused followed-settings probe reported 10 cases, zero mismatches, and exact results through Python, shell, and Pi. The recorded gate below ran the full verifier.

## Try it

Run this on the build machine to replay the owner save and read the exact-head merge answer without touching your settings:

```sh
VERIFY_SAVE=1 python3 /var/tmp/docket-n0r.7-ticket-rules/capture.py save-preview merge-answer
```

The script seeds a scratch Harbor project and a synthetic pull. It prints `UI save verified via CLI` with the owner rule, and `CLI explanation` with the exception as the reason. The fixture, seed, binaries, and raw captures are in `/var/tmp/docket-n0r.7-ticket-rules/`. This is a native window check. There is no preview unit, URL, database, walkthrough JSON, or browser recording. No window was left open.

## Review notes

- **Standards.** The editor uses an explicit transition table. The first recorded gate caught missing CLI route coverage and help examples. The second caught the missing owner-command inventory expectations. The follow-up commits fix all three. The checkout is clean.
- **Spec.** The six approved Option A states match the captures above. The ticket record is separate from the project values. A looser Approve changes only the named running build when its head, evidence, and changes qualify. This build does not switch any project over or sync the exception records to another machine.
- **Risk.** The existing guard inventory covers the storage path and both flagged write commands. The merge cases cover the allowed ticket, a one-way change, and a protected-folder change. The stale-preview test proves an older preview cannot overwrite a newer save. The window also discards a cached explanation when its ticket rule record differs. `--owner` remains a role assertion checked by the installed guard, not an identity check in the CLI. No real GitHub merge was attempted.
- **UX.** The title and status stay first. Both comparison rows fit at 1600 px, and the warning and both actions fit at 800 px. Direction is explicit in text as well as color. The warning sits next to Save (proximity), and the controls and labels follow Project Settings (Jakob's law). Keyboard focus reached Cancel and Save. No brand guide was present, so the check used Docket's native tokens.

## Final gate

Passing HEAD: `b160e80ccd6fd8ac461edb70c5f8dd1ba5d78782`. The receipt is `~/dev/utils/docket/builds/docket-n0r.7/gates.json`. It records the local tracking base at gate time as `a64b0a6d3b26fa2214f522d7d9f86f391ae145d5`; the before capture uses the brief's base shown above.

The recorded commands ran in this order, and all exited 0:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

Terminal `t932` ended with `gates feat/docket-n0r.7-ticket-rules: ok`. The recorded Rust test step took 738 seconds. Per the coordinator's instruction, the rerun left `RUSTC_WRAPPER` empty after the previous run's sccache clients stalled. Only this build's gate process stopped. The shared daemon was untouched.

Commits: `5cb2356a` implements the feature, `d3f9cae4` completes CLI catalog coverage, and `b160e80c` records the owner commands in the guard test. No further implementation work remains. Publication belongs to the coordinator.

All scratch terminals have exited. No test agents were started. Main evidence terminals: `t911` (final capture), `t8w0` (keyboard save), `t90b` (workspace sweep), `t90y` (guard probe), and `t932` (final gate). Earlier gate terminals: `t8v2`, `t8xs`, `t910`.
