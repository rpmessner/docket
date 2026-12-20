# docket-y18 build report

## What changed

- `docket question new` refuses a repeat of an answered text, choice, or confirm question on the same ticket. It compares the title and ask after trimming their edges, prints the earlier answer and its ID, and files nothing. Withdrawn questions and differences in wording do not match.
- **Always give this answer** is available on local text and choice questions. It sits beside Send answer for text and beside the option heading for choice, where an option click submits immediately. The owner can also use `docket question answer ID --owner --always …`. A standing answer applies across tickets in the same project. Reopening ends its standing effect.
- Agent call, confirmed by the coordinator: if both a standing answer and a different answer on the current ticket match, print the standing answer and its ID first, then `Earlier answer on this ticket: ID`.
- Confirm questions cannot save or reuse standing answers. Design, multi, and review questions do not participate. No merge or Go approval path changed.

## Evidence

- CLI integration tests: 42 passed. The first exact-repeat test initially filed a second question and exited 0. The standing test initially rejected the owner flag. The precedence test initially printed the local answer instead of the standing answer. All three now pass, with checks for an unchanged question list, withdrawal, near matches, reopening, and confirm refusals.
- Native GPUI tests exercised checkbox placement, mouse and keyboard submission, choice picks, and the absence of the control on confirm and multi questions. The original scroll-cue test passes without changing its size or assertions. The wake fixtures now use distinct asks and still pass their routing and step checks.
- The [image manifest](evidence/manifest.json) contains the before and after for `docket-y18/answer-always` at 1198 logical pixels in dark mode and 658 in light mode. The renderer outputs 2× PNGs. The timetable data are made up. Before images show the launch base; after images show the final tree.

## Review

- **Standards: Ready.** The existing question state machine still owns every transition. Always is answer metadata, and the checkbox is a draft preference scoped to a question revision. Fixed the Clippy findings without suppressions.
- **Spec: Ready.** CLI tests cover both repeat rules and the coordinator's precedence decision. The first full run found that putting Always below choice options overflowed a previously fitting card; moving it beside the option heading fixed that and makes it visible before a choice submits. Old fixtures that filed identical follow-ups now use distinct titles without weakening their assertions.
- **Risk: Ready with a downgrade caveat.** The important invariant is that only current, replayed text or choice answers can be standing. A core test rejects an Always flag on a pull acceptance, the approval closure passed without changing its projection, and existing question files still round-trip byte for byte. The paired projection masks the local-only flag and tests that it retains the full stored revision token. An older *local* binary will reject a saved question containing `always`; downgrading after owners use Always is not a drop-in rollback. Live paired-device testing and local downgrade were not attempted.

## Try it

From `~/dev/utils/repeatask`, run the native input test. It seeds its own temporary checkout and checks the checkbox and saved answer at both widths:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib answer_always_form
```

Run the CLI `questions` integration suite to see the repeat checks against scratch repositories:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test questions
```

This is the native app, not a registered devserve app. There is no preview unit, owner, URL, database, browser walkthrough JSON, or video. The brief specifies no browser checks. No scratch window remains open.

## Final gate

`check_gate docket-y18: ok` and `gates feat/docket-y18-repeat-questions: ok`. [Gate receipt](gates.json) records exit 0 for all three commands at `667faf0194c08eec4b544ed306e4ed4df68601a6` and base `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`. The cached integration tip was already the base, so no tip merge was needed. `docket check` in the main checkout returned `valid: true` with no errors and unrelated work-branch and ticket warnings.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-y18 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts'
```

Commits: `0e107741934359e5ab9a26414cb1ab8dbea544eb`, `3dc2ba718b71d052297cf716af55e7e6af5d50fa`, `4e12758309d0871f7779ae98e1f8df1ca420fa8f`, `0ab51a953b4fe9656c6c9335e6b77e2299b51616`, `667faf0194c08eec4b544ed306e4ed4df68601a6`. The worktree is clean. Nothing was pushed or merged.

## Remaining work

None for this ticket. Allowing owners to set Always from a paired machine is a possible follow-up, not included in this build. No test agents were launched. Finished command terminals: `t45j`, `t45p`, `t46c`, `t46m`, `t46z`, `t470`, and `t471`.
