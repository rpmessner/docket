# docket-dnc.43 — coordinator roles

Branch `feat/docket-dnc.43-coordinator-roles` in `/home/rpmessner/dev/utils/docket-roles`, clean, base `43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6`. Not pushed. No PR or merge. Decision 43 amends 35, 37 and earlier notice wording. README and CLI help updated.

- `36f265782ce9efd49b0a613b95fc42ca0fd2dde6` ticket first
- `971689c61f3d7ee7c6b6c1de59539ccc5c1346d4` role observation, machines, routing, CLI, controls and tests
- `c5c8993ac3e26f505724d00ddeee34f66eb3063a` decision and README
- `91f4b206b3a7baa3d05a1a4498a790256311dcdc` reconcile earlier routing wording found in review

## State machines

State-machine skeleton: separate exhaustive `machine!` tables in `crates/docket-core/src/coordinator/{link,global}.rs`. Type-system discipline: observed role is Repo, Global, Neither or invalid Conflict. A Covered route carries `global_address`, not a repo focus target. Unlabelled agents are candidates for an owner's Go click, never automatically adopted.

Repo table (observations replace any state):

| From | Event | To / effects |
|---|---|---|
| any | Unavailable / DeliveryProblem | Offline / Trouble respectively |
| any | Found / Fallback / Candidates / Empty / Hangup | Own / Covered / Choose / Uncovered / Ended respectively; ClearFocusError |
| Covered, Uncovered | Start | Starting / Launch |
| Ended | Resume / Fresh | Starting / Launch or LaunchFresh |
| Own | Focus | Focusing / FocusTerminal |
| Choose, Covered, Uncovered, Ended | Select matching current candidate | Choose / Label |
| Starting, Focusing | any action | Busy |
| otherwise | Start / Resume or Fresh / Focus / Select | NotEmpty / NotEnded / NotConnected / NotChoosing |

Window global table:

| From | Event | To / effects |
|---|---|---|
| any | Unavailable / Found / Empty / Conflict / Hangup | Offline / Present / Missing / Several / Ended respectively |
| Missing | Start | Starting / Launch |
| Present | Focus | Focusing / FocusTerminal |
| Ended | Resume / Fresh | Starting / Launch or LaunchFresh |
| Starting, Focusing | any action | Busy |
| otherwise | Start / Focus / Resume or Fresh | NotMissing / NotPresent / NotEnded |

A labelled hang-up is the newest finished match with exit 129 or 143, absent a live replacement. Separate live discovery and optional history. Missing is amber and does not block Own. Conflicts name the terminal(s) and remedy. Herdr's role field is a string; combined comma-separated roles and conflicting legacy assignments are refused. No automatic relabelling.

## Launcher and skills handoff

| Operation | Repo | Global |
|---|---|---|
| Start or Resume | `coordinator-start --focus REPO` | `coordinator-start --global --focus` |
| Start a new one | `coordinator-start --focus --fresh REPO` | `coordinator-start --global --focus --fresh` |
| Focus only | `coordinator-start --focus --expect ADDRESS REPO` | `coordinator-start --global --focus --expect ADDRESS` |

Global has no repo argument. Same success grammar, prefix `global:` instead of `repo:`: `global: started at A`, `global: already running at A`, `global: focused A`, or exactly `global: last coordinator OLD ended by hang-up at TIME` then `global: resumed OLD at NEW`. Existing repo parsing retained. 60s command, 15s confirmation. Refuse with exit 1 and one stderr line; usage error 2 (including global plus repo) shows a one-line update prompt. No focus-to-start retry. Confirm Start against the corresponding live label; repo Focus always rechecks an own address. No `--expect GLOBAL REPO` path.

Skills repo owner: global named `global` from home, `role=global-coordinator`; repo `role=coordinator` in checkout. Never accept the global as repo focus or reuse target (revisit sk-nda.18). Update consumers of JSON as below. For a repo without its own coordinator, only report the gap and merge owner-approved PRs. That restriction belongs to the skill; Docket routes the notices with “This repo has no coordinator.”, not new merge policy. No external launcher or skill files changed.

## `docket coordinator --json`

Flat map retained; reserve top-level `global`, not a checkout path. Example:

```json
{"global":{"source":"global","address":"t99"},"/code/alpha":{"source":"covered","global_address":"t99"},"/code/beta":{"source":"own","address":"t42"}}
```

- Repo `label` → `own`, `repo` → `repo_config`, each with `address`; `agent` removed. Old repo `global` → `covered` with `global_address` only, **address omitted**, including legacy global coverage. `ambiguous` has addresses and fix; `unreachable` has reason; `conflict` has fix; `not_configured` has no address.
- Global record `global` or `global_config` has address; `missing` and `offline` have source only; `conflict` has fix; `ended` has nested `ended:{address,exit,when}` (when in ms). Never iterate `global` as a repo. Only a repo's `address` is a repo focus target.

## Owner migration — not performed

Ryan: label one dedicated session outside all repos `role=global-coordinator` and separate sessions in each desired main checkout `role=coordinator`, including Docket. Remove conflicting old assignments. Verify the distinct addresses with `docket coordinator --json`, then remove top-level `coordinator` and `[coordinators]` address entries, leaving launcher settings intact. Run `docket check`. Both legacy forms have one release of fallback and a separate deprecation warning in check and window. No owner config edits. During the first workspace test, older CLI tests inherited ambient config and surfaced the two deprecation warnings; those fixtures now isolate XDG config. Subsequent gates and checks used scratch config.

## Evidence and review against base

**Standards:** no protected file or lint exceptions changed. State tables and tests in core; effects outside. No child agents. All commit hooks passed. `git diff --check 43c2a1b...HEAD` clean.

**Spec:** regression initially observed t2 (unlabelled) instead of t1 (global); `coverage_never_grants_repo_focus` now passes. TABLE assertions cover action eligibility. CLI fixture asserts label priority, legacy fallback, offline, ambiguity, absence of a covered address and both warnings. Rendered GPUI tests with recording hc and launcher: `coordinator_controls`, `ended_coordinator`, `global_controls`, `global_unsupported`, `unlabelled_requires_click`, `choose_live_session`. Exact argv logs verify both repo starts, independent global start/focus/resume/fresh, and no global focus in repo controls. Conflict tests cover both labels and multiple globals. `queue`, `go_tab_wakes_once`, `catch_up_once`, step, answer and pull cases exercise delivery, replacement and missing routes. Historical implicit-adoption spec wording corrected in final commit.

**Risk:** CLI shape is intentionally different for scripts. Executed CLI test `routing::labels_precede_config_and_coverage_never_exposes_a_focus_target ... ok`; rendered test `input_tests::wake::coordinator_controls ... ok`. Real launcher/Herdr integration and owner migration deliberately not exercised. Recheck launcher compatibility in skills before rollout. Integrator: watch `view.rs`, `connection.rs`, `pulls.rs` and wake tests for sibling overlap. One parallel gate hit ETXTBSY copying the recording runner; same-filesystem hard link fixed it. Two subsequent full gates exited 0. No scratch desktop windows opened; Hyprland PIDs 3182468 and 3340348 did not match the worktree's scratch runtime.

**Affordance critique:** first render spent a separate row on global and made Missing look like an error. Moved global beside picker and changed Missing to theme yellow. Final captures: clickability, state visibility, CTA clarity and discoverability pass at both widths. Header Focus or Start is separate from status-line Start coordinator; Resume primary and Fresh secondary. No clipping in sampled controls.

Captures (2× scale, made-up alpha, 658 and 1198 logical px): `/home/rpmessner/dev/utils/docket-roles/target/roles-final/watch-{connected,global,none,ended,ended-global,present,global-ended}-{658,1198}.png` respectively Own, Covered/config, Uncovered/Missing, repo Ended, repo Ended with coverage, Present/Covered by label, global Ended. Contact sheet `/home/rpmessner/dev/utils/docket-roles/target/roles-final.png`. Preserve before removing worktree.

`XDG_CONFIG_HOME=/home/rpmessner/dev/utils/docket-roles/target/roles-scratch/config scripts/gate.sh` exit 0; window 250 passed. `docket check` valid; pre-existing stale Go warning docket-b1n left alone. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (417 tests, 0 expectations)
Ran 10 tests in 0.249s
OK
```

## Try it

From the worktree, `cargo test -p docket-window --locked --lib -- coordinator_controls global_controls ended_coordinator global_unsupported unlabelled_requires_click` runs the recording launcher clicks. `cargo test -p docket-cli --locked --test coordinator` checks the JSON and notices. For fresh PNGs point `DOCKET_WATCH_SHOTS` at an empty scratch directory for the window tests. Expect only the top bar to offer global Focus; with coverage the bottom says “No coordinator for alpha · covered by global t99” and offers only Start coordinator. No live launcher needed.
