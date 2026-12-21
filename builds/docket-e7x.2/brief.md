# Brief: docket-e7x.2

## This build
- Ticket: docket-e7x.2
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-e7x.2 on fix/docket-e7x.2-mac-enroll
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): macenroll
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-e7x.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-e7x.2: after the owner enrolls a Mac and installs its updater through the supported path, it pins this desktop (Herdr name and id) and a machine alias, the LaunchAgent finds hc under launchd's default PATH, and the Mac checks in so the desktop counts it, with no hand edits. Missing pieces get a clear status, not 'rejected'.


## Read first
- `AGENTS.md`; `docket show docket-e7x.2` and the notes on docket-e7x in `~/dev/utils/docket` (work_mac's read-only findings).
- `scripts/enrollment.py`, `scripts/updater_schedule.py`, `scripts/updater_hc.py`, `scripts/schedule_os.py`, `scripts/updater_checkins.py`, and `scripts/mac/` (check.sh and the install path).
- docket-mac's report (`builds/docket-mac/`, merged as #462) for how the owner installs today.


## Tickets
docket-e7x.2

## Skills
- `tdd` at the updater's Python seams: enroll from scratch, poll under launchd's PATH, check in against a fake desktop.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Enrollment is the updater's trust anchor: pin the desktop's name and id from `hc machine ls`, shown to the owner for confirmation at enroll time; never pick one silently when several are listed. The alias is the owner's, validated by the existing rules.
- The LaunchAgent must find hc with launchd's default PATH (/usr/bin:/bin:/usr/sbin:/sbin): resolve an absolute hc path at install time and pass --hc, or set PATH in the plist; say which and why. Linux's systemd unit gets the same treatment if it has the same gap.
- Record the rejection reason (MalformedReceipt text) as last_error in schedule-status.json, so a stuck machine can be explained; that covers docket-e7x.1 too if it's small, otherwise say so.
- Nothing on work_mac or this machine's real updater changes. Test with made-up data and scratch homes. When it's done, write the owner's re-enroll and reinstall steps for work_mac in report.md (exact commands, what they should see); I'll file them as a step.
- The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. I'll ask work_mac for a Mac check of your head. Write report.md and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-e7x.2 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-e7x.2. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
