# Ticket rules integration report

Blocked on the dependency advisory in `docket-geg`. The four conflicts are resolved locally. Nothing was pushed.

## What changed

Local merge commit: `fbed7fbd8ee55300c914aae284ba481ad0bf820d`. Its parents are the published feature head `5341370fb9b0dfe538e1741061b6a106710ca534` and main `0d061683ebaf2460c65cac62e08e16584f37658c`.

- Kept both sets of cases in `verify-merge.py`: ticket exceptions and skipped-review refusals. The shared fixture takes `copy_approve` and `skipped` as separate keyword arguments.
- Kept route coverage for both ticket rules and model defaults. Kept the ticket-rule store module and the visibility model defaults needs for the shared settings path.
- Kept Install stage evaluation from main and the ticket exception's always-on approval protections. The skipped-review recheck is unchanged.

## Evidence

Captured: 0d061683ebaf2460c65cac62e08e16584f37658c fbed7fbd8ee55300c914aae284ba481ad0bf820d

All six pairs were recaptured from the new base and the resolved tree with the same native fixture, crop, and theme. `~/dev/utils/docket/builds/docket-n0r.7/evidence/manifest.json` lists the 12 PNGs.

| Capture | Differences from the approved mockups |
| --- | --- |
| `none-1600` | Building spinner frame only, before and after. |
| `stricter-1600` | Building spinner frame only, before and after. |
| `looser-1600` | Building spinner frame only, before and after. |
| `both-1600` | Building spinner frame only, before and after. |
| `save-preview-800` | Building spinner frame only, before and after. |
| `merge-answer-1600` | Spinner frame and the synthetic build's real `loop.md` link. `Documents (1)` replaces `Documents`, and the link moves the divider and write-up below it. The rules and merge cards match the mockup. |

The native save persisted `approve=never`, `looser`, `owner`. The synthetic pull's human answer named the ticket exception, and its JSON returned `settings_allowed` at the exact head. The focused guard probe passed 12 cases with no mismatches across Python, shell, and Pi. It covered the ticket exception, one-way and protected-folder refusals, and the skipped-review refusal.

The recorded workspace test step passed, including `catalog_routes_keep_their_jobs`, `only_the_owner_can_make_approve_looser`, `owner_approve_exception_applies_to_a_running_build_and_agent_review_is_stricter`, `merge_names_the_ticket_exception_and_keeps_protected_changes_waiting`, `ticket_rules_set_show_and_clear_are_scoped_to_one_ticket`, and `card_shows_none_stricter_looser_and_both_in_the_settings_words`.

## Try it

```sh
VERIFY_SAVE=1 python3 /var/tmp/docket-n0r.7-ticket-rules/capture.py save-preview merge-answer
```

This replays the native save and merge explanation against the scratch Harbor project. Expect `UI save verified via CLI` and `CLI explanation` in the output. The script seeds the fixture and closes the private window. There is no preview unit, database, URL, walkthrough JSON, or browser recording for this native check.

## Review notes

- **Standards.** The remerge diff contains only the four reported conflict files. Formatting, Clippy, the no-desktop build, and the workspace tests passed.
- **Spec.** Option A and the five ticket-rule choices are unchanged. The before and after captures match the approved layouts, with the fixture differences noted above.
- **Risk.** Both approval safeguards and skipped-review fixtures remain in the verifier. The focused guard probe passed. This resolution did not change dependencies, advisory policy, the owner record location, or the merge verdict JSON. No real merge through the forge was attempted.

## Follow-ups

`Store::review_skipped` in `crates/docket-core/src/pull/receipt/store.rs` rechecks skipped review using the factory project rule, not the effective ticket rule used by `repo rules`. When they differ, the recheck can disagree about whether Review applies. The coordinator asked to keep the recheck fail-closed and unchanged here, and will file this separately. A follow-up should decide precedence and test both tightening and loosening at the pinned head.

## Final gate: blocked

Attempted HEAD: `fbed7fbd8ee55300c914aae284ba481ad0bf820d`. `~/dev/utils/docket/builds/docket-n0r.7/gate-fail-3.log` records the exit 1 from `cargo deny`. `RUSTSEC-2026-0724` flags locked `zbus` 5.19.0. A separate run against the pristine `0d061683` checkout reproduced the same failure. No passing receipt exists for the merge head.

The ordered gate commands were:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

The gate stopped during command 1, after `gate: test 1191s`. The four verifier unit tests passed separately. The full verifier was not reached by the gate. Its optional standalone run was stopped when the coordinator asked to wait for `docket-geg`.

Remaining work: wait for `docket-geg` to land and for the next merge round, then rerun the same gate list. Build, capture, probe, and gate terminals: `t98w`, `t991`, `t9ck`, `t990`, `t9ds`. No scratch windows remain open.
