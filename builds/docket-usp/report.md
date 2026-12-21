# docket-usp report

## What changed

- `README.md`: new section `### Machines follow desktop installs`, placed after "Another machine's tab" and before "Coordinators on another machine". It covers:
  - enrolled machines build the desktop's last good install on their own (five-minute poll, background build, relaunch only on click);
  - enroll with `scripts/bootstrap --enroll --desktop NAME`, check with `scripts/bootstrap --check`, revoke with `scripts/bootstrap --revoke`, and remove with `--remove`;
  - a table of the revision-line states, quoted from `crates/docket-window/src/machines/revision.rs`;
  - where to look when stuck: Details, `bootstrap --check`, `~/.local/share/docket/updater/schedule-status.json`, macOS `schedule.out.log` / `schedule.err.log`, and Linux `journalctl --user -u docket-updater.service` / `systemctl --user list-timers docket-updater.timer`.
- Only `README.md` changed. No code, specs or tickets.

## Commits

- `4f4cc14f` docs(docket-usp): explain machines following desktop installs
- `7747f417` merge of integration tip `453743d6` (PR 368), made at the coordinator's request so the gate runs on current main. It brought in other tickets' records and `builds/docket-jwf/*`. No conflicts. The README change is intact.

Nothing was pushed, and no PR was opened or merged.

## Evidence

- Commands and states named in the section exist at `7747f417`:
  - `scripts/bootstrap --help` lists `--enroll`, `--check`, `--revoke`, `--remove`, `--desktop`, `--desktop-id`;
  - `--remove` confirms by typing `remove`; `--enroll` confirms by typing `enroll`;
  - the five-minute interval comes from `POLL_SECONDS = 300` in `scripts/schedule_os.py`;
  - unit names come from `scripts/schedule_os.py` (`docket-updater.timer`, `docket-updater.service`);
  - the status values `offline`, `rejected`, `replayed`, `incompatible updater`, `ready` are written in `scripts/updater_schedule.py`;
  - pill text "Relaunch to update" comes from `crates/docket-window/src/update.rs`.
- The eight revision-line labels are quoted from `revision.rs`: Updating, Ready to relaunch, Waiting for hook update, Waiting for fork, Waiting for reconnect, Retrying, Version unknown, Automatic updates not enabled.
- Final gate, run from the main checkout under the shared lock, at HEAD `7747f417`:

```
check_gate docket-usp: ok
gates docs/docket-usp-readme-updater: ok
exit=0
```

- The gate command recorded is the Done-when command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. It was run earlier at `4f4cc14f` (pre-merge) with the same output, then re-run after the merge.

## Review notes

- **Standards:** README voice follows the surrounding sections: short sentences, bold for UI labels, placeholder `NAME` for the desktop (no hosts, accounts or paths). Only `my_mac`/`work_mac` names appear, as the brief allows. No findings.
- **Spec:** Each state copy matches the code. Two corrections to the brief's list, both to match the source:
  - the brief lists "Updates not enabled"; the code text is "Automatic updates not enabled", which I used;
  - the brief's list omitted "Waiting for fork" and "Waiting for hook update"; the code has both, so I included all eight.
  No findings open.
- **Risk:** Docs only. No persistence, wire formats, public APIs, shared config or concurrency change. No findings.
- **Fixed:** none needed.
- **Open:** none on the diff.

## Unverified

- I did not run enrollment, revoke or the revision line on a live machine. The commands are checked against their source and `--help`, and the copy is quoted from code. The end-to-end check (enroll a viewer, read the line in a window) still needs the owner's machine.
- "Where to look" paths are from the scheduler code; I didn't confirm the logs on a real Mac or Linux box.

## Try it

No user-facing product change: the change is README text only. No preview unit, browser check or walkthrough was made, as the brief's "Browser checks: None" and "Design: None" require.

## Discovered work (not filed; coordinator to file if wanted)

- The commit hook's `docket check` in the main checkout reports `valid: true` with warnings: many tickets uncommitted for 24–42 hours (for example docket-06e, docket-4kb, docket-lqi), "no Go" on docket-2ht.7 and docket-2ht, and claimed tickets with nothing running (docket-4bo.16, docket-lqi.5, docket-lqi.17, docket-tc8). Records need a publish pass.

## Sessions

- No child sessions started. No terminals to stop.
