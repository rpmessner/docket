# Report: docket-3tw (build round)

Written by the coordinator (t2j6). The build (t2kz, Gemini 4 Neon) committed the feature and asked for its gate, then stopped when the model's monthly allowance ran out. The coordinator merged the integration tip, ran the gate, fixed what it found and recaptured. Everything below was checked by the coordinator.

## What changed
Branch `feat/docket-3tw-local-evidence`, head `4f22f64e8a5c1ca73d0b2507e1fd8ada6b328005`, built to the owner's pick Marked (docket-q-6da211668298f8fd).

- `9468096b` core: in a linked repo, design questions and pull request evidence may name repo-relative local pictures instead of `pr-assets` URLs. `valid_local_path` accepts only relative `.png` paths without `..`, backslashes, schemes, whitespace or control characters; `open_local` opens them through `docket_platform::open_beneath`, confined to the ticket repo. Unlinked repos are unchanged.
- `4d94cdf6`, `b54ffd38` window: the Marked UI. "On this machine" pill on the evidence banner, design card and viewer. The ready banner reads "Design evidence ready · N local pictures". A missing local picture reads "Not ready · 1 local picture missing" with "Check again" and blocks Approve ("Missing local picture blocks approval"); Send back stays available. The viewer shows the repo-relative path and reads files directly, with no GitHub download retry.

## Fixed by the coordinator
- `069dcf25`: the banner row wraps, and D4's two-way gap added row space, moving Send back and Approve 6 px between checking and ready. That broke `pull_buttons::stationary_actions_and_guarded_approval`, which fails at the build's own `b54ffd38` and passes on the tip; the gap is now column-only. The banner's test name for remote evidence went back to the tip's full title, which `wake::marked_pull::two_marked_tickets_and_a_late_label` (from the tip) reads.
- `5c003105`: the unlinked capture expects that full title.
- `4f22f64e`: the test name moved inside the test-only `hit!` so release builds have no unused variable (clippy, `build.warnings = deny`).

## Tests
- `docket-core/tests/local_evidence.rs`, including `local_path_validation_confines_to_relative_pngs` (`../escape.png`, `builds/../escape.png` refused)
- `input_tests::local_evidence::linked_repo_loads_local_design_question_without_gh_and_opens_local_viewer`, `linked_repo_missing_local_picture_blocks_approval_and_recovers_on_check_again`
- Pull button, marked-pull wake and local evidence tests: 26 passed at the head.

## Evidence
- Gate: `closeout.py gate docket-3tw` recorded `scripts/gate.sh` exit 0 at `4f22f64e`.
- Captures: `capture_local_evidence` re-run at `4f22f64e` into `evidence/` (7 changes, each with its own Before from the unlinked flow).

## Not verified
- The Mac run and a real linked repo on work_mac; requested after publish.
- The build's own code review: not recorded before it stopped.

## Fixed after the first Mac check
- `bb90c0d7`: a failing local evidence wait lists the banners shown (diagnostic).
- `39c13b27`: work_mac showed no pull loaded at all; the test stubs called `/usr/bin/cat`, which macOS lacks. They use `/bin/cat`, like the rest of the suite.
- `da02f31d`: formatting of the diagnostic (the gate caught it).
