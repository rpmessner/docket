## Summary

```text
crates/docket-window/src/input_tests/
  footer_scope.rs      Keep all four edges of "2 stalled" inside the button at 1198 dark and 658 light.
  stalled_display.rs   Remove the button when the live build read is lost in the same window.
                       Show "4 stalled", not "5 stalled", with an unreadable question.
```

Tickets: docket-xg4.47

## Evidence

Each test passed against unchanged product code at base `29730edbf4c0191cd17c404208c147a63857b16d`. Each then failed with exit 101 at its intended assertion when run with the mutation below. The command for each run was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked TEST`, with `TEST` replaced by the test name.

| Test | Temporary product mutation | Assertion failure |
| --- | --- | --- |
| `full_stalled_label_fits_inside_button_at_both_footer_widths` | In `view.rs`, changed the stalled button height from `26.` to `8.`. | `1198px Dark`: the 18.5px-high label was outside the 6px-high button bounds. |
| `stalled_button_disappears_when_live_build_read_becomes_unknown` | In `lib.rs`, made `Shell::set_builds` return `false` immediately on `Err`, leaving the old read intact. | `1198px: stalled button still visible after losing the live build read` |
| `unreadable_question_does_not_increase_stalled_count` | In `display_state.rs`, made `stalled_display_count` also accept `Some(Unreadable::Question)` without changing the Board or List projection. | `expected the unreadable question to stay out of the stalled count, but saw 5 stalled` |

After restoring all three mutations, `cargo fmt --all --check` passed. The same test command with `input_tests::footer_scope::` passed 4 tests, and with `input_tests::stalled_display::` passed 7. `docket check` was valid with no errors and unrelated ticket warnings. HEAD `5de2dfb6f7ba2637e0b6eaed074c94d81acf7b10` is clean and changes only the two test files.

The sole final gate command was:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.47 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

On that HEAD, fmt and Clippy passed. Workspace tests stopped on the expected pre-existing `tests::host_protocol_stays_in_forge` failure at `collision_model.rs:341`. `scripts/gate.sh` exited 101 and closeout exited 1. No passing gate receipt; later checks were not reached. See `builds/docket-xg4.47/gate-fail-1.log`. The brief directs this build to stop on that failure and leave the fix to docket-p9m.19.9 / PR #506.

There is no product change to try or capture.

## Merge Danger

**Door:** Two-way.

**Blast Radius:** Tests.

## Review notes

- Standards: No findings. The tests reuse the fixtures and rendered targets without adding helpers, production hooks, or lint exceptions. No live window review for this test-only diff.
- Spec: No test-scope findings. All three cases passed on the pinned base and each caught its intended regression. The full gate is blocked as described above; rerun after the separate base fix.
- Risk: Not triggered. The diff changes no persistence, wire format, public API, shared config, or concurrency.
- Herdr command terminals, all exited: `t6bj`, `t6br`, `t6bv`, `t6bx`, `t6bz`, `t6c0`, `t6c1`, `t6c2`. No child agents, previews, or live windows started.
