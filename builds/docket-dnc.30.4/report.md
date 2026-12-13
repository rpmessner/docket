# docket-dnc.30.4 — Build limits

Branch `feat/docket-dnc.30.4-build-limit`, clean against base `2c39fa6434e0b2ba221190ac45c6fc5ade474cd4` plus:

- `efd4079f3e96706aac389282f82017ac5f709740` — shared limits, live terminal count, CLI, skill and tests.
- `5468349d06b0823f088d4d5ff475f3750d689826` — footer indicator, limit controls and tests.

No push, PR, merge, install or real ticket/config edits. **Coordinator follow-up:** update the external dispatch skill as agreed. Ryan's check remains open.

## Dispatch

Run `docket capacity --json` in the repo before each launch. Use only an ID from `next`, label the terminal `ticket=<id>` and recheck. This is a snapshot, not a reservation. Docket launches nothing. A separate read verb keeps `ready --go` an array and avoids adding a Herdr call to normal readiness queries. `docket --skill` gives this dispatch procedure and prohibits agent changes.

`running` counts all live ticket-labelled terminals, including repeats in `ids`. `repo_running` matches exact ticket prefixes. `remaining` is the smaller headroom under `limit` and `repo_limit`, floored at zero. No caps: `status` is `no limit configured`, `remaining` null, all eligible go IDs except already running ones in `next`. Missing, slow or incomplete hc: `running`, `ids` and `remaining` null; `next` empty. Never treat that as idle. The window reuses the bounded background poll; no live data is persisted.

## Ryan's check

Click **Builds** at the bottom right. Set the global or current repo limit with +/−; Clear removes it. Zero pauses new work. Compare `docket capacity --json` with the footer. At capacity expect “Go waits: limit reached” and `next: []`; raising the binding cap should make room. CLI equivalents for Ryan: `docket build-limit 3 --ryan`, `docket build-limit 1 --repo --ryan`, `docket build-limit --repo --clear --ryan`. The flag is an assertion like go, not authentication. The window config uses `[builds] global` and `[builds.repos] <prefix>`; repos sharing a prefix share a cap. Changes use a lock, TOML-preserving edit and atomic replacement; symlinked config files are refused.

## Evidence

Scratch demo repo, stub hc only. Same open window on silent workspace 15; changing the config by CLI refreshed it. PID 3094754 closed; checked remaining docket clients' runtime paths, none in `/tmp/dnc304.qyRX3I/run`.

- [Before](evidence/before.png): two terminals, three slots; CLI returned `remaining: 1`, `next: ["demo-jb1"]`.
- [After](evidence/after.png): two terminals, two slots; CLI returned `remaining: 0`, `next: []`.
- [Full window](evidence/window.png): board keeps the approved ticket visible while the footer explains the wait.

Red first: missing capacity and build-limit verbs; footer click missed. Green: CLI-only suite and Clippy, 73 window tests including a rendered pointer click saving the repo limit, `docket check`, `git diff --check`, and `scripts/gate.sh` exit 0. CLI tests cover unset, global, tighter repo cap, duplicate IDs, priority, over limit, zero, clear, missing hc, Ryan assertion and unrelated config preservation.

Gate tail (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (181 tests, 0 expectations)
Ran 9 tests in 0.243s
OK
```

Review against base: Standards — platform owns config location even without GPUI; disclosure uses `docket_fsm` and TABLE tests. No protected edits or suppressions. `toml_edit` already locked, now direct with writer support. Spec — additive caps and unlimited unset behavior follow coordinator clarification; unknown prevents dispatch. No blocking findings within this checkout. Reconcile window config fields/platform exports with the notifications build at integration and rerun the gate.
