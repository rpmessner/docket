# docket-dnc.37.20 — Coordinator controls

Branch `feat/docket-dnc.37.20-coordinator-control`, clean at `8cb9c6e`. No push. `8277e53` ticket first, `079a543` implementation and tests, `e857bfd` merged split-desk through `ce6a89e` (docket-idn), `8cb9c6e` README and spec decision 35.

**Integration prerequisite:** install skills sk-nda.17 before trying Focus. At verification time the installed `coordinator-start` still lacked `--expect`. I read its argparse definition and source, not a live invocation, per the no-real-launcher rule. It reuses and focuses an existing labelled coordinator even without `--focus`, starts and focuses a new one with `--focus`, exits 1 on caught failures, but prints `herdr-app unavailable` on stderr and exits 0 without focusing if layout lookup fails. The window surfaces that warning. No skills files changed.

## State-machine skeleton

Extended `crates/docket-core/src/coordinator/link.rs` and removed the window's separate click machine. One pending action per main checkout, including linked worktrees.

| State | Start | Focus | Select |
| --- | --- | --- | --- |
| None | Starting / Launch | refuse | refuse |
| Global (verified no local session) | Starting / Launch | Focusing / FocusTerminal | refuse |
| Connected | refuse | Focusing / FocusTerminal | refuse |
| Choose | refuse | refuse | Choose / Label |
| Trouble, Offline | refuse | refuse | refuse |
| Starting, Focusing | busy | busy | busy |

Fresh observations: Unavailable → Offline, Found → Connected, Fallback → Global, Candidates → Choose, DeliveryProblem → Trouble, Empty → None. A global route without verified local absence still identifies itself as global but does not authorize Start. Watch-only repos keep their existing read-only status. Errors appear alongside the restored controls.

## Launcher

Per-repo override, then `coordinator_start`, otherwise `coordinator-start` on PATH at invocation. Direct argv, no shell. Both Start buttons use `--focus REPO`; plain `REPO` remains the external start form. Focus only: `--focus --expect ADDRESS REPO` with the address shown and selected checkout, including global fallback. This form must never start. Reject gone/wrong target or offline app with nonzero exit and one stderr line. Success is `repo: already running at ADDRESS` (Start also permits `repo: started at ADDRESS`). Please confirm skills accepts global fallback and this exact reply. An option rejection (exit 2 or stderr naming `--expect`) asks for an update. No retry as Start. A custom executable must reject unknown options before doing work. Timeout: 60 s command, 15 s confirmation; late command results are discarded, not killed.

## Verification

- Initial rendered test failed on the base: `missing Start coordinator`. `cargo test -p docket-window --locked coordinator_controls` passed after the change. Recording executable and isolated hc; actual GPUI mouse events at 658 and 1198. None → Start → Focus; global lead → focus t99 → Start one for alpha → click updated t42 without reload. Exact argv checked, default PATH, no config.
- `coordinator_failures`: missing executable names setting, old argparse rejection, first stderr line only, terminal gone restores Start, offline preflight suppresses invocation. `start_live_session`: Go click, path with spaces, per-repo precedence, failure/retry, one catch-up. `session_between_render_and_click`: no duplicate launch. `ambiguous_until_claimed`: Trouble refuses both. Table and slow command tests passed.
- `scripts/gate.sh` after merge: exit 0, 237 window tests passed. Log `/tmp/dnc3720-gate.log`. Tail: `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; platform boundary passed; `text guard ok (394 tests, 0 expectations)`; `Ran 10 tests ... OK`. `docket check` valid; existing stale Go mark warning docket-b1n. `git diff --check` clean.
- Captures: `/tmp/dnc3720-final/watch-{connected,none,global}-{658,1198}.png` (six PNGs), status crops `/tmp/dnc3720-final/strip.png`. Reproduce with `DOCKET_WATCH_SHOTS=/absolute/empty/directory cargo test -p docket-window --locked coordinator_controls`. Offscreen only; no scratch desktop window created. Hyprland check found no matching scratch runtime. No real launch, focus or owner window interaction.

## UX critique

Clickability and discoverability pass: bordered neutral controls are distinct from text, beside Builds without overlapping at either width. State visibility passes for all three captured states. CTA clarity had a minor issue: global Focus and Start initially had equal visual weight. Changed secondary Start to an outline on the background; final captures show the filled focus control first, without warning color. Hover and busy states not captured.

## Standards

Reviewed against `baf902653df0f8900a0ffd141d7e125c54333263`, separating the requested upstream merge (`ce6a89e`). One table, effects outside core, no exceptions or guard changes. No findings. Declined: independent review of upstream onboarding changes.

## Spec

No Docket-side findings. Live integration depends on sk-nda.17; declined to judge the uninstalled launcher or actual Herdr foreground behavior.

## Risk

Safety fact (tested at the executable boundary): a focus click never invokes the start form, even after an option rejection. Gate: `test input_tests::wake::coordinator_controls ... ok`, `test input_tests::wake::coordinator_failures ... ok`, `test input_tests::wake::session_between_render_and_click ... ok`. Remaining dependency: only the launcher can enforce no creation during a race after preflight (`connection/start.rs:41`). Check its global, vanished-address and unavailable-app tests before rollout. The UI cannot prevent an arbitrary misconfigured program from ignoring arguments. No other findings.

## Try it

After installing the new launcher, run `cargo run -p docket-cli --locked -- ui` in this checkout. Select a listed repo with no local session and a global fallback. Click **Coordinator: name (global)** to visit the global terminal. Return and click **Start one for repo**. Expect a new foreground repo coordinator and its name replacing the global label without restarting Docket. Click the new name: the same terminal should come forward. On a repo with no fallback, **Start coordinator** is available both in the status line and Go.
