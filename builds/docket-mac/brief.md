# Brief: docket-mac

## This build
- Ticket: docket-mac
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-mac on fix/docket-mac-checkin
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): checkin
- Base: 3abd2c9bd2920d79f2aa452cbf8727119356c74b
- Report: ~/dev/utils/docket/builds/docket-mac/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-mac: an enrolled Mac checks in with the desktop and reads its receipt. The updater's hc exec calls pass stdin with -i and decode hc exec --json's base64 stdout and stderr, so `docket updater check-in` writes a registry entry and the footer counts the machine. Close the gap that hid it: a check that runs the real hc exec locally.


## Read first
- `AGENTS.md`; `docket show docket-mac` in `~/dev/utils/docket` (the reproduction is in its body); the updater scripts it names (check-in sending and the desktop receipt read) and their tests (updater_checks.py, test_checkins.py); `hc exec --help`; skills ticket sk-d0k (`cd ~/dev/utils/skills && docket show sk-d0k`), the hc version contract check, which is closed: reuse its pinned version and contract rather than inventing a second one.


## Tickets
docket-mac

## Skills
- `diagnosing-bugs`: reproduce both failures against the real local hc exec first (no stdin without -i; base64 stdout), as the ticket did.
- `tdd`: the real-hc contract test fails before the fix.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Add a test that runs the real `hc exec` on this machine (a local target, made-up payload): stdin delivered only with -i, stdout and stderr base64 in --json. Skip it with a clear message only when hc is absent; never fake it. Keep the existing fakes, but make them match the real contract (base64, -i), so they can't drift silently again.
- Decode base64 in one shared place used by both the check-in ack and the receipt read. An undecodable reply is reported as a bad reply, not as 'desktop unreachable'.
- You can't reach work_mac. When Linux is green, commit and send me the head plus the exact Mac commands; I'll push and ask the work_mac session to run them. Never contact work_mac yourself.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN, the real-hc check and the gate, and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-mac --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-mac report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-mac --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-mac. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
