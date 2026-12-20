# docket-a05 report, round 5

Status: **complete**. The locked gate passes at HEAD `3be1987ca3857cc6035290e125928ec8c37c15f9`. That HEAD includes integration tip `d84186e2`, merged as instructed.

## What changed

- **Relaunch fails to start docket** (`0b8ac52c`, docket-q-b0a52a002a21cce2). The card shows "Couldn't relaunch: the installed docket didn't start. Reinstall it, then try again." The raw reason, with the path and the `--version` failure, goes only to the window's log as a new `relaunch_failed` record, and `docket ui events --summary` prints it as "could not relaunch: …".
- **Drafts can't be saved** (`fea1de1a`, docket-q-72d8b235fb91c7ba, owner's pick). The card shows "Couldn't relaunch: your drafts couldn't be saved, so the window stayed open." The raw error goes only to the log. Both cases share one path, `Shell::relaunch_failed(Failure, reason)`.
- **Capacity fix** (`a8ec4f2a`, `fix(cli): drop redundant BTreeMap paths in capacity`). This is the edit you specified: three `unused_qualifications` warnings that came from the tip and failed the gate. The serde `skip_serializing_if` string is untouched. Tip `d84186e2` carries the identical edit, so the merge stayed clean.
- **Merges:** `83f3e354` (tip 550e856a), `a372b2fa` (tip 8d8483a8), `3be1987c` (tip d84186e2).
- **Unchanged, as the owner answered:** the dot stays anchored to the tab corner, and the different-revisions state stays as built.

## Evidence

Captured: 550e856addcb493711e057a7505e06e3cfd4aef1 a8ec4f2a2d5a2abad5b5ce098438830b09f0fadb

**Captures and the later tips:**
- Tips `8d8483a8` and `d84186e2` don't change window or CLI rendering code. Since `550e856a`, the code changes are only the same capacity edit plus the gate-slot scripts. `git diff a8ec4f2a a372b2fa -- crates scripts Cargo.*` is empty.
- My head changed after the captures (the drafts copy, `fea1de1a`). So I rebuilt at the final HEAD `3be1987c` and recaptured three views. Each equals the evidence exactly, 0 px with no fuzz: `marker-rest-dark-1198`, `newer-dark-1198` (card open), and `relaunch-failed-dark-1198`.

**Befores and afters:**
- Befores are from a tip build (`git archive 550e856a`). The tip's before still equals the approved `before.png` at 0 px.
- Afters are at HEAD. Setup is the same as round 4: my own headless sway, `env -i` with isolated XDG dirs, made-up revisions A (`abc1234…`) and B (`def5678…`), and real pointer clicks.

**Manifest** (`evidence/manifest.json`, unchanged names). Diff = pixels that differ from the approved picture (6% fuzz):

| change | after vs approved |
|---|---|
| docket-a05/marker-rest-dark-1198 | 0 |
| docket-a05/newer-dark-1198 | 164 (header text anti-aliasing, card corners) |
| docket-a05/newer-dark-658 | 54 (dot anchored to the tab corner, as approved this round) |
| docket-a05/older-dark-1198 | 147 (header anti-aliasing) |
| docket-a05/unknown-dark-1198 | 223 (header reads "window unknown") |

These are the same numbers as round 4.

**Extras in evidence/, not in the manifest:**
- `before-/after-relaunch-failed-dark-1198.png`: the owner's start-failure copy, no path on screen (approved copy, not a picture).
- `before-/after-different-dark-1198.png`.
- `after-newer-nobadge-dark-658.png`.
- `live-before-relaunch-open.png`, `live-after-relaunch.png`.

No drafts-failure capture: that case needs a missing state dir or a failed write, which I didn't stage live. The new test covers its copy and its log line.

**Live checks at `a8ec4f2a`:**
- **Relaunch failed:** with a broken binary at the sandbox's installed path, the window stays open and the card shows only the owner's sentence. The log holds `relaunch_failed -> …/target/a05/inst/docket --version failed`, and `ui events --summary` prints "could not relaunch: …".
- **Relaunch succeeded:** the old window's exe read `…/inst/docket (deleted)`. The new window runs `…/inst/docket ui` with `source_sha def5678…` and generation 2, and its shot equals the cleared before at 0 px. Path used: `current_exe()`, `(deleted)` stripped, unmanaged path kept as is.
- **CLI warning:** B against window A prints one stderr line, with exit 0 and valid JSON. B against window B prints nothing.
- **Outside press** closes the card (equals the resting view at 0 px).
- **Crashes:** none from docket in this round (`coredumpctl`).

**Tests:**
- `failed_relaunch_shows_the_owner_copy_and_logs_the_path` and `drafts_save_failure_shows_the_owner_copy_and_logs_the_error`. Each asserts the copy is painted, no painted name holds the path or the raw error, and the reason is in the window's log.
- `leaving_failed_drops_the_failure`.

## Review (diff against 44217cb9, this session, no subagents)

### Standards
- Pass. Failures are a `Copy` enum with fixed copy as `const`s, logged through the existing `Shell::record` and `Detail` pattern (as `WakeFailed` and `NoticeFailed` are). The card machine is unchanged.
- Out of scope, fixed only as instructed: the capacity warnings.
- Declined to judge: the tip's own code.

### Spec
- Pass, for both owner answers: copy on screen, raw error in the log only, a test for each.
- Open, Minor, carried from round 4: keyboard access for the dot and the pill. The mark also refreshes only at startup and activation.

### Risk
- **New log kind `relaunch_failed`, wire format.** I expected an older CLI's `ui events --summary` to fail on it; running real binaries shows it doesn't. With `--since 0` over a log that contains the record, the tip CLI exits 0 with 111 lines, skipping the line, while the new CLI prints all 112 including "could not relaunch: …".
- The reason, with a local path, is written to the window's own log in the state dir, as the owner asked. It's the same place `WakeFailed` reasons already go.

## Remaining or discovered work
- Keyboard access for the dot and the relaunch pill.
- The GPUI 0.3 Wayland keymap panic (round 4), third-party.
- The integration branch had the capacity clippy failure until #405 carried the same fix; nothing is left there.

## Final gate
Command, run from the main checkout in the new form without the outer flock:

`timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a05 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

    check_gate docket-a05: ok
    gates feat/docket-a05-revision-marker: ok

Passing HEAD: `3be1987ca3857cc6035290e125928ec8c37c15f9`. Gate command list recorded: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `~/.agents/skills/dispatch/scripts/closeout.py` resolves to `~/dev/utils/skills/skills/dispatch/scripts/closeout.py`.

## Try it
No preview or walkthrough: this is the desktop window, and the brief lists no browser checks. After you install this build under an older running window:
- Click the window. An amber dot shows on the Local tab; click it for the card.
- "Relaunch to update" reopens the window on the new build with no dot.
- If the installed docket can't start, the card says "Couldn't relaunch: the installed docket didn't start. Reinstall it, then try again." `docket ui events --summary` shows the reason.

## Sessions and processes
- No hc terminals or child sessions were started.
- My scratch sway, virtual keyboard and sandbox windows were stopped by PID and verified gone.
- `pkill -f` was refused by the guard ("stop a process by its recorded PID with kill <pid>"); I used `kill <pid>` as it says.
- The only docket window on Hyprland is the owner's (pid 468628, `~/.cargo/bin/docket`, real runtime), untouched.
