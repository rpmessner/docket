## Summary

Tickets: docket-b34

`instruction:<12 lowercase hex digits>` → Held with the supplied reason → no timeout or owner step → `docket release <ticket-id>` on resume.

The shared hold parser now accepts this target on write and reload. `docket hold --help` documents it. No reason matching, window layout changes or new accounting rules.

## Evidence

- **Before:** All three new tests failed at hold creation with `expected a valid wait target`.
- **After:** All three passed. Two hours later, Go accounting reports Held and the dependant is BlockedBy with no problem. The window test checks Held, the exact pickup reason and Your steps 0. CLI tests reject empty, short, long, uppercase and non-hex IDs.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. 1,064 Rust test passes, zero failures; `advisories ok, bans ok, licenses ok, sources ok`; `text guard ok (1074 tests, 0 expectations)`; Python suites 10 and 23 OK. Main checkout `docket check`: valid, no errors, unrelated warnings.
- No separate preview: this is a hold format change. Scratch Git store, built CLI stdout:

```text
$ docket hold app-vbe --reason Stopped --waits-on instruction:f960114c3a07 --json
{"reason":"Stopped","waits_on":"instruction:f960114c3a07","by":"t42","at":"2026-12-17T16:10:01.887877714Z","approved_at":"2026-12-17T16:10:01.882001585Z"}
$ docket check --json
{"valid":true,"errors":[],"warnings":["Global build limit unset. The owner can set it in Builds."]}
$ docket step list --json
[]
$ docket release app-vbe --json
"app-vbe"
$ docket hold --list --json
{}
```

Captured: 1f3b796e262759a8baf5c5fbc0f505fea23f9df2 12a8e0921bf67b881e779e6687fccaf7a9496cfe

## Merge Danger

**Door:** Two-way only after releasing instruction holds with the new CLI.

**Blast Radius:** Repository

Install the updated desktop CLI and relaunch the window before enabling the skills stop writer (sk-y87 / sk-o52). Replace the untargeted re-scope hold with `--waits-on instruction:<id>`, keeping the reason and resume command. The installed old reader returned `invalid hold` (exit 2) for both `check` and `hold --list` on the scratch record. Old `check` passed after release. The coordinator approved staged rollout, not mixed-version access.

## Review notes

- Standards: No findings. One shared parser, exhaustive target handling, no new status, dependencies or lint exceptions.
- Spec: No findings under the agreed rollout. Existing re-scope expiry and owner-step paths are unchanged. The stop reason comes from the writer.
- Risk: Older direct readers reject the literal target. Upgrade first as above. No JSON field or locking changes. Desktop deployment, remote routing and the skills switch were not tested in this build.
- No scratch terminals or windows left open. No push or PR.
