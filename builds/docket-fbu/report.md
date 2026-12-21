# docket-fbu build report

## What changed

`docket question new` refuses to save a `choice` or `multi` question with options on a `design` ticket unless there are at least as many distinct captures as options. It counts ticket-scoped pinned PNG references in unlinked repos and relative PNG paths in linked repos, without downloading images or checking files. It does not infer which capture belongs to which option; that is what `--kind design` is for.

The refusal says: “Ask with --kind design and a capture for each option. A rough mockup is enough for a structure question.” Other kinds, unlabelled tickets, and the existing design proposal validation are unchanged. No window change; the design-pack skill edit is out of scope.

## Evidence

- RED (`t50f`): `cargo test -p docket-cli --no-default-features --locked --test questions design_ticket_refuses_choice_or_multi_without_images` failed on the original code: the CLI exited 0 instead of 2 and returned a newly saved choice with `evidence: []`.
- GREEN (`t51c`): `cargo test -p docket-cli --no-default-features --locked --test questions` passed 48 tests. The CLI cases check absent, non-image, insufficient, duplicate, and wrong-ticket evidence; exit 2, recovery text, and no saved question; and successful unlabelled choice, design-ticket text/confirm, sufficient pinned images, linked local images, and a mapped design proposal.
- `docket check` in the ticket checkout returned `valid: true`, no errors, and unrelated repo/ticket warnings.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. The external `verify-merge.py` check against the local Claude hooks and Pi house guard (`t50w`) passed: 79 receipt cases and 5 carry cases with zero mismatches; 441 file sets and 137 command checks with zero discrepancies. All three guard paths were switched.

## Review notes

- **Standards:** The first workspace gate (`t519`) caught disallowed direct file writes and untyped JSON in the new tests. Fixed with the existing fixture seeding pattern plus rename, and typed `Vec<Question>` parsing. No open findings.
- **Spec:** No open findings. The CLI tests cover the ticket’s blocks/passes examples and the coordinator’s distinct-capture threshold. No browser or window check: no window changes.
- **Risk:** No open findings. The load-bearing fact is that a refusal happens at admission before publication, not on replay or after saving. Level 4: the CLI test checks that `question ls --json` remains empty after all ten refused invocations. The question and merge checks exercise unaffected paths. No storage schema, JSON shape, or state-transition changes.

## Final gate

Passing HEAD: `bf1783c0d86f105e7cf3596826f97e1a9a4bc142`. The cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` is an ancestor; no merge was needed. Commits: `cbc818c93f732e76a37f05acd9500ec5a9d64e10`, `bf1783c0d86f105e7cf3596826f97e1a9a4bc142`. Worktree clean.

Ran in the main checkout via `hc run --bg` (`t51d`):

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-fbu --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0, pinned in `builds/docket-fbu/gates.json`). Terminal output:

```text
check_gate docket-fbu: ok
gates feat/docket-fbu-structure-needs-pictures: ok
```

All command terminals exited: `t50f`, `t50q`, `t50t`, `t50w`, `t519`, `t51c`, `t51d`. No child agents or previews. No implementation work remains; publication and ticket close belong to the coordinator.

## Try it

For a scratch-repo CLI check (no preview unit, database, walkthrough, or recording applies), run from the build worktree:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test questions design_ticket_refuses_choice_or_multi_without_enough_distinct_captures
```

Expect one passing test. It runs the built CLI with both kinds and checks the refusal, its next step, and that nothing was saved.
