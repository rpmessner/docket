# Build report: docket-p9m.21

## What changed

p9m.16 already accepts a passing gate check at the pushed head on `build → publish`. The new CLI regression test passed before any reader change. A stage move alone, a failed gate at that head, or the same passing gate without review in a personal project all return `missing`. `Stages::load` and the verdict evaluator did not change.

From the project checkout, run `docket repo review-routing --json`. It reads owner settings and the shared factory on the cached default branch. It does not fetch, call `gh`, read tickets, or require a pull request.

| Project setting and factory state | JSON |
| --- | --- |
| Prototyping | `{"project_type":"prototyping","needs_review":false}` |
| Personal | `{"project_type":"personal","needs_review":true}` |
| Production, including a valid registered row with no `type` | `{"project_type":"production","needs_review":true}` |
| Unknown type, missing or ambiguous registry entry, or unreadable settings | `{"project_type":null,"needs_review":null}` |
| Known type with unavailable factory policy | `{"project_type":"prototyping","needs_review":null}` for a prototyping project |

Dispatch can use the literal `false` review result for routing. The lookup is not a merge verdict. Only `docket pull show --json` evaluates permissions against a pull request and its head.

## Evidence

- The existing-reader check `cargo test -p docket-cli --no-default-features --locked --test receipt build_to_publish` passed on the base reader.
- **RED.** With a stub, `cargo test -p docket-cli --no-default-features --locked --test receipt review_routing` returned two nulls instead of `prototyping` and `false`. The registered-row test then failed separately with two nulls instead of `production` and `true` before the registry default was added.
- **GREEN.** `cargo test -p docket-cli --no-default-features --locked --test receipt` passed all 54 CLI receipt tests. The no-PR test detects any `gh` call. The factory test changes the cached review rule and checks that both the lookup and verdict follow it, then removes the ref and checks that the lookup retains the type but the verdict refuses. The existing byte-for-byte production JSON and personal verdict tests were unchanged and passed.
- `docket check` in the main checkout returned `valid: true`, with no errors and unrelated work-branch and ticket warnings.

## Review

- **Standards.** No open findings. Fixed Clippy findings by keeping the CLI renderer out of the generic read handler, using explicit failure branches, and asserting literal CLI JSON. Fixed the first workspace gate's help test by adding a second usage example. Boundary discipline kept one factory policy loader for the lookup and verdict. No new lint exceptions or persisted state.
- **Spec.** No open findings. A valid registered row without an explicit type uses the spec's production rule. Unknown and unreadable settings never become production. No stage-log or approval-rule change. Dispatch stage wiring belongs to sk-zss.4.
- **Risk.** No open findings. Proof level 4: the CLI fixtures exercise real Git refs and exact-head verdicts. They show that a working-tree factory edit changes neither result, an unavailable policy does not approve, and production remains byte-for-byte unchanged. No live GitHub merge or installed dispatch run was attempted.

## Final gate

Passing HEAD `3daab7151e99e189a5681c20f8d010be1b4e2061` includes the current integration tip `40833877aa09603d4933ec455ff2bb578aa23583`. Commits: `5f25715a` adds the lookup and tests; `3daab715` fixes the help examples. The worktree is clean. p9m.20 was not integrated at the coordinator's direction. If it lands first, merge its tip, reuse its `ProjectMergeSettings` split, and run the gate again.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.21 --gate-timeout 5400 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-p9m.21: ok
gates feat/docket-p9m.21-proto-route: ok
```

`builds/docket-p9m.21/gates.json` records the command at exit 0 on the passing HEAD. No child test agents, previews, or scratch windows. Finished command terminals: `t4th`, `t4tk`, `t4tm`, `t4tn`, `t4tq`, `t4ts`, `t4tt`, `t4tv`, `t4tx`, `t4ty`, and `t4tz`.
