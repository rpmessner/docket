# docket-e7x.7 — verification of the merged Mac updater fix

No product changes, new commits, or PR. The fix (`452424a7`, `8b093680`) came in through PR #537. The worktree is clean at the dispatched base, `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`.

## Acceptance evidence

All four tests below passed on the dispatched base. They use temporary Git repositories on Linux and simulate macOS code signing. The workspace gate also ran the CLI updater integration with the binary it built at this HEAD: all 49 Python updater tests passed.

| How to check | Merged tests in `scripts/updater_checks.py` |
| --- | --- |
| Legacy B refuses its ancestor A and names both commits; a descendant of B is accepted. | `Rollout.test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed` asserts both revisions and no build or activation. `Rollout.test_mac_accepts_a_descendant_of_the_reviewed_install` verifies the active receipt names the descendant. With enrollment drift, `Rollout.test_mac_reports_a_hand_install_once_without_running_or_replacing_it` also asserts both commits and no activation. |
| Matching enrollment identities do not permit the downgrade. | `Rollout.test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed` revokes and re-enrolls with the installed CLI's identity before presenting the ancestor. |
| A changed hand install reports its own state and re-enrollment command once, not a failed check-in on each retry. | `Rollout.test_mac_reports_a_hand_install_once_without_running_or_replacing_it` repeats the scheduled poll across an offline interval; it asserts `hand install` with no `failure_stage`, one stderr notice, zero check-ins, and no execution or replacement of the unreviewed CLI. |
| Unreadable history refuses rather than guessing. | `Rollout.test_mac_refuses_when_installed_history_is_unavailable` asserts the error names both revisions, with no build or activation. |

Historical red replay: loaded `scripts/managed.py`, `scripts/updater.py`, and `scripts/updater_schedule.py` from `452424a7^` in memory and ran the same four merged tests against them. `test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed` and `test_mac_refuses_when_installed_history_is_unavailable` failed because the old updater returned `Current` instead of `Retry`; `test_mac_reports_a_hand_install_once_without_running_or_replacing_it` failed because the old schedule status was `retry` instead of `hand install`. The descendant case passed as a positive control. No files or refs were changed for this replay.

Exact messages, with placeholders for the fixture commits:

```text
Target <target> does not descend from installed <installed>.
Cannot verify update history from installed <installed> to target <target>.
Found a hand install at <installed>. Run scripts/bootstrap --revoke and enroll again to hand it back to the updater.
```

When the hand install differs from enrollment and the target is refused, the notice includes the refusal sentence followed by the hand-install sentence, separated by a space.

## Review notes

- **Standards:** No branch diff to review against the brief's base.
- **Spec — CLI-only gap:** With a legacy CLI but no `Docket.app`, `managed.legacy()` reports `Unmanaged install at <home>/Applications/Docket.app` before consulting the CLI probe. A fixture with a reviewed CLI advertising a valid revision demonstrated `Retry`, no build, and no activation against both an ancestor and a descendant target. This fails closed and cannot downgrade that install, but also cannot adopt it or give the special re-enrollment notice. The coordinator deferred any change to this case.
- **Risk:** The merged scheduler test covers notice persistence across polls and an offline interval without executing an unreviewed CLI. Managed-to-managed updates still take the existing generation-based path. No live Mac, real code signing, or LaunchServices check, per the brief.

## Gates

- `python3 -m unittest discover -s scripts/mac -p test_install.py` — 4 passed.
- Focused command from the worktree:

  ```sh
  DOCKET_TEST_CLI="$(command -v docket)" PYTHONPATH=scripts python3 -B -m unittest -v updater_checks.Rollout.test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed updater_checks.Rollout.test_mac_accepts_a_descendant_of_the_reviewed_install updater_checks.Rollout.test_mac_refuses_when_installed_history_is_unavailable updater_checks.Rollout.test_mac_reports_a_hand_install_once_without_running_or_replacing_it
  ```

  Result: 4 passed.
- `docket check` in the main checkout — valid, no errors; existing inactive-claim warnings.
- Final gate, Herdr `t7b7` (exited 1), from the main checkout:

  ```sh
  timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
  ```

  `check_gate`, formatting and Clippy passed. Workspace tests exited 101 on the unchanged base: 1,103 window tests passed and 2 failed. `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content` reported `missing pull reason`; `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits` did not display `sent to River lead`. The remaining gate steps did not run. Full output: `builds/docket-e7x.7/gate-fail-1.log`. There is no passing full-gate receipt and no changed path that requires a post-commit check.
