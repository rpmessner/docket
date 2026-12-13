# docket-dnc.40 — Live coordinator routing

Branch `fix/docket-dnc.40-coordinator-routing`, clean, not pushed. Commits:
- `e5934f133ff7c3e02bae95f5093ebdfbb21bae9a` implementation and tests
- `c7267d8e9480d6126514cdec00cc4bf5399d434a` README and decisions 22b/22c

The branch also includes the coordinator’s ticket update `e464a8e`. Reviewed against `a00a7f01bb933526e739dd85f9eaf541d607430d`.

## What changed

The old window picked an address from config before checking whether the terminal was live. The guard refused the finished terminal, only the journal showed the failure, and the queue comparison treated the mark as seen. Starting a new session could not create another queue edge. `evidence/red.log` shows the saved Go mark with no send instead of the expected t42 line.

The window and `docket coordinator --json` use the same resolver in `docket-core/src/coordinator.rs`. Build labels and routes share a bounded Herdr snapshot. No discovered address is written to config. The current foreground folder takes precedence over the launch folder; paths resolve against the Git main checkout.

| JSON source | Rule |
| --- | --- |
| `label` | One live `role=coordinator` in the main checkout |
| `agent` | Otherwise one foreground agent there, no parent or ticket label |
| `repo` | Otherwise the reachable `[coordinators]` address |
| `global` | Otherwise the reachable `coordinator` address |
| `ambiguous` | Multiple matches at either discovery step: stop, list addresses and fix |
| `unreachable` | No usable recipient or no complete Herdr snapshot |

**Tell the owner:** answers used to prefer the configured coordinator in the window, while the CLI only tried the asker. Both now call core `delivery::answer` after publication. The original live, same-name foreground agent gets priority; otherwise a coordinator gets a pointer, not private text. A failed send is not automatically repeated. Window Resend uses the current route. CLI failures warn on stderr and return `delivered: false` on the successful JSON write. Decision 22b records the new rule. No change to merge authorization.

Go receipts live only in the window. Startup with an existing recipient still seeds silently; a new reachable address receives one batch. The 15-second poll runs on hidden workspaces too. A failed answer receipt is window-local: `check` can read it from a running window, not reconstruct it from Git after exit.

## Verification and review

- `scripts/gate.sh` exit 0, `docket check` valid, `git diff --check` clean. Both commit hooks passed. `evidence/gate.log` includes 123 window tests. CLI and window cases cover stale addresses, optional config, aliases, linked checkout, ticket/parent exclusions, missing agent, blocked foreground, two plain or labelled sessions, no Herdr, one catch-up, asker first, renamed asker, pointer privacy and explicit Resend. `evidence/answer-red.log` is the pre-change CLI receipt failure.
- `verify-merge.py`: 437 file sets, 136 command checks, 0 discrepancies (`evidence/merge.log`).
- Scratch window, workspace 15 silent, isolated config/runtime/state and stub `hc`: `evidence/five-go.png`, `workspace.json`, `check.json`, `state.json` show five waiting marks. Introducing an unlabelled top-level agent without editing tickets or config cleared the warning (`after.png`, `caught-up.json`, `agent.json`). `wakes.txt` contains exactly one `send --json --if idle t900 [docket] ready: app-4rr app-gks app-p98 app-urq app-zxy`. Earlier `warning.png` exposed missing receipt state in the capture path; fixed in `shot.rs`. All scratch windows closed and remaining docket PIDs checked by runtime directory.
- Standards: receipt FSM and table test, no protected changes or lint exceptions. Spec: ordering, warning visibility, persistence boundaries and updated answer policy covered. Risk: live address, name, app and foreground are checked before typing. `idle`/`working` still use `--if`; `done`/`error` can race after `get`, so only validated wakes or pointers go through that path. No real-agent paste test by design. Watch `view.rs` for the sibling pane merge. Ready for coordinator review.

Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (249 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.269s

OK
```

## README section

### Start a coordinator

Open one top-level Herdr agent session in the repo’s **main checkout**, not a linked
worktree. Start with `docket capacity --json` to see which approved tickets fit.
No config edit or label is needed. Run `docket coordinator --json` to see which
terminal the window will notify and why.

The window looks first for `role=coordinator` in that folder, then for a single
foreground agent with no parent terminal or `ticket` label. If two agents qualify,
it sends nothing. Pick one with `hc label t7 role=coordinator` (replace `t7` with
its address). If neither rule finds a session, the window tries the optional
per-repo address, then the global one. It never saves a discovered address.

Keep the window open. When a new coordinator appears, it gets one line listing
ready Go marks. If notices are waiting, look for `!` on the repo button and the
reason under Builds. `docket check` and `docket ui state` also report delivery warnings.

The CLI and window send answers to the original asking agent first. If that
terminal is gone or renamed, the coordinator gets a pointer, not the answer text.
If delivery fails, the answer stays saved. Choose **Resend** in Questions for a
window answer. The CLI warns on stderr and reports `"delivered": false` in JSON.
