# docket-nwi.17: Slot rows in Work approvals

Work approvals uses the same ranked read as `docket capacity`. Slot details sit under the ticket title and remain visible when the row is collapsed. The window sends the grant notice for a new grant. It does not send a generic Ready wake while slot ranking is enabled, including while the ranking read is loading or paused.

The existing ledger uses sentence case for labels such as “Building” and “In review”. Slot labels now match it. The casing change did not affect CLI labels or wire keys.

## Evidence

Captured: 3dc6286fabc6f51c23a8a45165990188bb841be5 5606764601175d3457d7e4e0b343fd8e048ec0ef

- [Revision-pinned comparisons](evidence/compare/): `granted`, `lapsed`, `running-ungranted`, `waiting-design`, `waiting-fix`, and `waiting-new` each have a `before.png` and `after.png`. Both revisions ran against the same fixtures with the same 750 × 320 crop. The taller crop includes the old Stuck rows. I checked each binary's embedded source SHA, all 12 image dimensions, and all six pairs. At merge commit `56067646`, the three `input_tests::wake::slots` tests and three `input_tests::kit::footer` tests passed. The conflict resolution feeds Work approvals and the local Builds footer from one capacity read. The native window showed one grant both in the row and in the footer. The full gate receipt below remains for `0fba8c76`.
- [After pictures](evidence/after/): all ten states, in a 750 × 247 dark crop matching the picked pictures. The waiting-new and waiting-design fixtures contain an extra real row for the fix round ahead of the demo ticket. The directory also contains the window read, CLI capacity output, and recorded Herdr messages for the relevant states.
- Headless Sway ran the native binary against scratch Git projects, real wait-history files, and a recording Herdr client. `waiting-new.json` shows the same third place and two jobs ahead in the window and CLI. `granted.json` shows `next: ["docket-demo"]` and exactly one grant notice, even after the CLI reread. Neither case sent a Ready wake. `error.json` shows no grant on permission failure and a return to “next in line” after write permission was restored.
- `cargo test -p docket-window --locked input_tests::wake::slots -- --nocapture` passed all three tests with three build jobs and three test threads. The cross-project grant test first failed because the old window sent `[docket] ready: test-1.1`. The case test first failed because the collapsed row rendered the lowercase pickup label.
- `docket check` in the main checkout returned `valid: true`, no errors, and existing warnings. No scratch window or compositor remains. No test-agent sessions were started. All command terminals exited, including the final captures (`t3gg`) and final gate (`t3gf`).

## Review

### Standards

No open findings. The window projects the existing slot lifecycle and does not add a second ranking rule or a new lifecycle. The feature diff is whitespace-clean against the integration tip. The rendered regression test checks sentence case rather than deriving the expected label from `Pickup::label()`.

### Spec

No open acceptance gaps. The native views cover new, design, and fix waits; grants; lapses; ungranted builds; loading; history errors; empty; and parked. At the picked width the title and detail align, the detail does not crowd the ID, and the error and warning use words as well as color. “Try again” has no button, as in the picked picture. The window retries on its poll. The Board and Builds indicator are outside this slice.

### Risk

The CLI and window share `Machine::read_with`, including the same lock around live observation, ranking, and history append. Only the reader that appends a grant sends its notice. The running native window plus the CLI reread proved the one-notice case. A history append failure granted nothing. The window does not lift a project's lapse pause. This slice adds no history fields and preserves the self-fix report handling from the integration tip. I did not install on the owner's desktop or measure polling cost across the owner's full project list.

## Try it

After the coordinator relaunches the native build, open **Decisions → Work approvals** and look at an approved ticket waiting for a slot. The collapsed row shows its place under the title. A granted ticket shows a start deadline in the same spot. For isolated reproduction, run `python3 .pi/nwi17-capture.py` from the build worktree after building `docket-cli`; the script seeds its own projects and history, records the messages, and closes the headless window. No browser preview, walkthrough, or video applies to this native build.

## Commits and final gate

- `60f472f6` implements ranked slot rows and the wake change.
- `e42aaca2` merges integration tip `7eb28887a86cc6be8c6372b81724dcc1fb1d6542`.
- `0fba8c7613c8573c5f17e16242db2df53f18386b` matches the ledger's sentence case and is the passing head.

Ran from the main checkout:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.17 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The command exited 0 with `check_gate docket-nwi.17: ok` and `gates feat/docket-nwi.17-slot-rows: ok`. [Gate receipt](gates.json) records the exact gate command and passing head. The earlier run on `e42aaca2` was cancelled while it waited for a machine gate slot; it did not run checks.
