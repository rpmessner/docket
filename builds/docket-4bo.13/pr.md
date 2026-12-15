## Summary

Remote window, slice 6: coordinators on another machine. From this window you pick a project on the far machine and start its coordinator there, focus its terminal in your Herdr, or resume one that ended. Tested against stand-ins only: the real launcher on the far side is not built yet (skills ticket sk-wrx).

This branch is built on the dead-coordinator branch (pull request 156), itself on park-project (145). **Approve 145 and 156 first**; until they merge, the diff here also shows their changes.

```text
far Go tab, top card
  no coordinator            "No coordinator running on <machine>."            [Start]
  starting                  "Sent"
  started                   "Coordinator: <machine>/t7 · Confirmed <time>"    [Focus]
  start refused             "Refused · Launcher unavailable"                  [Start]
  focus failed              "Could not focus coordinator. Check Herdr."       no second launch
  ended                     "Coordinator ended · 4 min ago"   [Resume coordinator] [Start a new one]
  several candidates        "Choose a coordinator"                            [Use this one]
  covered by the global coordinator: named, no project Focus;  parked project: no line

what the far side is asked to run (contract agreed with the skills coordinator)
  ~/.claude/skills/dispatch/scripts/coordinator-start --headless --json [--fresh | --resume-from <ended address>] REPO | --global
  exit 0 and {"address":"t8"} on stdout, or nonzero with a message; docket then verifies the live role and checkout
```

Start is an explicit owner action with a version, recorded once; it is never replayed automatically. Focus can only issue a navigation command for a verified address; if the terminal changed in between, nothing is sent. The window never starts the far Herdr and stores no session state. No new command verb on the far side.

## Try it

Not possible for real until the skills launcher (sk-wrx) is built and docket is updated on work_mac. The offscreen replay with made-up data, from this branch:

```sh
shots=$(mktemp -d) && DOCKET_MACHINE_SHOTS="$shots" cargo test -p docket-window --locked --lib machines:: && echo "$shots"
```

## Evidence

- CLI tests against a scratch repo with a stand-in Herdr and launcher: missing history, wrong returned address, stale version, duplicate id, resume versus fresh, global coverage including the dead-terminal warning, parked (7 passed).
- The action state table is checked for all 112 state and event pairs. Rendered tests click through choose, start, focus and resume; a terminal replaced between click and verification records no command.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip (run by the build; nothing has merged since).

Made-up data, offscreen captures (new screen, so no "before"):

| | |
| --- | --- |
| ![choose](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/658-choose.png?raw=true) several candidates | ![started](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/658-started.png?raw=true) started and confirmed |
| ![start failure](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/658-start-failure.png?raw=true) start refused | ![focus failure](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/658-focus-failure.png?raw=true) focus failed, no second launch |
| ![resume](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/658-resume.png?raw=true) ended: resume or start a new one | ![wide](https://github.com/rpmessner/docket/blob/bb9b1b195c703cde27be396ab5dc2ba905844aa0/docket-4bo.13/1198-started.png?raw=true) wide |

**Not verified:**
- Nothing here has run against a real second machine, a real Herdr connection or the real launcher. The ticket stays open for the owner's trial once sk-wrx lands.
- If a start is sent and its confirmation is lost, the card can stay pending; it does not retry by itself. Look in Herdr before starting again.
- An older docket window does not understand the new coordinator entries in its answer journal: update both machines together.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

A far machine's coordinator can now be started from this window; local coordinator behaviour is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
