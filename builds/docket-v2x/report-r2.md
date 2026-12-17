# Report: docket-v2x (build round)

Written by the coordinator (t2j6). The build (t2kx, Gemini 4 Neon) finished its commits and its recorded gate, then stopped when the model's monthly allowance ran out, before it could write this report. Everything below comes from the branch, its tests and the gate record, checked by the coordinator.

## What changed
Branch `feat/docket-v2x-target-branch`, head `1ae39d6a13f420676dc1f3317d1cb34660e380f4`, built to the owner's pick Grouped (docket-q-159bdbde1e192779).

- `5e122394` feat(pull): the receipt store learns the linked work branch. `approved_at_target(head, base_ref_name)` refuses a pull into any other branch with `WrongTarget`. `docket pull show` reads `baseRefName` from GitHub and reports "target branch does not match the linked work branch". Unlinked checkouts permit any target. A linked checkout whose code repo can't be read is refused.
- `2b83aff7` feat(window): linked cards show `head → base`. Off-target pulls leave the waiting count and the tab badge and sit under "Other target branches · N" with a muted stripe and pill, no buttons and the note "You merge and deploy this one yourself." The decision machine refuses Approve and Send back for them.
- `509955a4` style: formatting.
- `.agents/skills/verify-merge/verify-merge.py`: the corpus gains `linked-on-target` (approved) and `linked-off-target` (`wrong_target`) cases.

## Tests
- `pulls::tests::buttons::linked_repo_only_approves_its_work_branch`, `unlinked_repo_approves_any_target_branch`
- `input_tests::pull_buttons::linked::off_target_pulls_grouped_and_refused`, `unlinked_repo_keeps_approving_any_target_branch`, `capture_target_branch`
- `docket-cli/tests/receipt.rs`: linked on-target and off-target receipts

## Evidence
- Gate: `closeout.py gate docket-v2x` recorded `scripts/gate.sh` exit 0 at `1ae39d6a` (`builds/docket-v2x/gates.json`).
- Captures: the coordinator re-ran `capture_target_branch` at `1ae39d6a`. All four pictures match the build's byte for byte (`evidence/`; before pictures from the integration tip).

## Not verified
- Mac run and a real linked repo on work_mac; requested from the work_mac docket session after publish.
- The build's own code review pass: not recorded before it stopped.
