# Round 4: preserve both consumer contract additions

Merged cached `origin/main` (`a64b0a6d3b26fa2214f522d7d9f86f391ae145d5`) into `f77ffad3c81e2e1e0976ac399dd9d187b4edf3b6` locally. Passing HEAD: `b00d5914901df194eedda07bfdeff9ac0f64cd99`. The worktree is clean. Nothing was pushed.

The only conflict was in `crates/docket-core/src/consumer_contract.json`. I kept the six model-defaults entries and main's four question/step entries, including `reused` and `--one-ask`. No contract version change.

## Evidence

- The compiled `target/debug/docket contract --json` matched the source JSON. A duplicate-rejecting parser and comparison against both Git parents confirmed all 34 v1 launcher fields are exactly the union of the parents, including their values.
- Terminal `t8xz` exited 0: 13 core contract/model tests, 7 CLI contract tests, 4 CLI model-defaults tests, and both Projects entry tests (click/Back and Tab/Enter/Escape). Log: `/var/tmp/docket-n0r.15-model-build/r4-tests.log`.
- `git diff --check origin/main...HEAD` passed. `docket check` returned valid, no errors.

## Review notes

- Standards: reviewed against `9fc4a0af` and isolated the merge with `git show --remerge-diff`. Only the conflict markers needed removal. No open findings.
- Spec: the merged Projects menu retains **This machine · Model defaults** above the filter. No window, model store, or model command source changed since round 3. Kept all eight comparisons in `~/dev/utils/docket/builds/docket-n0r.15/evidence/manifest.json`, without recapture. The round 3 entry matches the picked 440 px menu, button and placement. Differences from the mockup remain the Building animation, minor text alignment and the real menu omitting “Nothing changed” for an unchanged project. The other seven screens were unchanged.
- Risk: no fields lost, no duplicate keys, no change to persistence or owner checks. No Critical or Important findings. Actual session startup remains the linked skills task `sk-04s.15`, not verified here.

## Try it

Run `docket contract --json` and inspect `launcher_fields`. Skills should read `docket model-defaults show --json` v1, not `<docket data>/settings/model-defaults/choices.json`. Use `next.builds.model.id`, `next.coordinators.model.id`, `next.owner_chat.model.id` and `next.issue_chat.model.id`. A null `model` means no permitted fallback. Preserve explicit overrides and running sessions.

No UI changes this round. Native preview: `python3 /var/tmp/docket-n0r.15-model-build/preview.py --case everyday`, then **Projects → Model defaults**. The script seeds disposable data. No browser unit, URL, database or walkthrough JSON. Recording and command: `~/dev/utils/docket/builds/docket-n0r.15/report-r3.md`, `evidence/model-defaults-native-r3.webm` (exit 0 in round 3). No scratch windows or child Pi sessions this round.

## Final gate

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t8y7` exited 0. `check_gate docket-n0r.15: ok` and `gates feat/docket-n0r.15-model-defaults: ok`. Total 2,910 seconds including 2,125 seconds queued. `~/dev/utils/docket/builds/docket-n0r.15/gates.json` records the base and passing HEAD above. Log: `/var/tmp/docket-n0r.15-model-build/r4-gate.log`.
