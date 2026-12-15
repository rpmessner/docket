# docket-dnc.37.20 — round 2

`866011e` on `feat/docket-dnc.37.20-coordinator-control`, clean. Updated README and focus-only parsing. `--focus --expect ADDRESS REPO` accepts a single `repo: focused ADDRESS` or `repo: already running at ADDRESS` line for the requested address. Start parsing unchanged. For global fallback the recording launcher verifies the global address **and selected checkout**.

The installed launcher now prints `focused ADDRESS`, but `existing()` still filters `role=coordinator` and requires `cwd.resolve() == repo` (lines 42–57). Global or unlabelled focus still needs skills-side support. Read source only. No desktop window opened or real launcher invoked.

## Captures and affordance critique

| State | 658 | 1198 |
| --- | --- | --- |
| Connected | [658](watch-connected-658.png) | [1198](watch-connected-1198.png) |
| None | [658](watch-none-658.png) | [1198](watch-none-1198.png) |
| Global | [658](watch-global-658.png) | [1198](watch-global-1198.png) |

Inspected all six freshly rendered footers. Clickability: pass. Rounded edges, a thin outline and a neutral fill distinguish the primary action without warning colors. State visibility and discoverability: pass. The global suffix and both actions fit beside Builds even at 658. CTA clarity: the initial equal-weight buttons competed; the outlined secondary Start now leaves global Focus visually first. No remaining issues in the captured states. Hover and in-flight states not pictured.

## Verification

- `coordinator_controls` reproduced the old false update warning on `focused t42`, then passed with both reply variants and real GPUI clicks. `focus_accepts_only_one_confirmation_for_the_requested_terminal` passed, including wrong addresses, bare replies, extra output and `started at` rejection.
- `scripts/gate.sh` exit 0, 238 window tests passed. Tail: cargo-deny OK, lint floor 68 entries / 6 crates, platform boundary passed, text guard 395 tests / 0 expectations, Python 10 tests OK. Log `/tmp/dnc3720-gate-r2.log`.
- `git diff --check` clean. `docket check` valid, same pre-existing stale Go warning for docket-b1n.
