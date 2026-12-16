# docket-lqi.4 round 2 — Mac owner checks

Committed `915c7efe3be983cac3eed5cdbbd1c6c2a4341a21` on `feat/docket-lqi.4-mac-check-scripts`. Clean, one commit ahead. The requested integration merge was already up to date at `34672225a513a1627368135e02a238eb3e3cafe9`. Owner accepted the protected scripts fingerprint in `docket-q-ca82b57c709b9b08`; the identical commit command then succeeded. No push, PR, ticket edits, child terminals or live windows.

## Try it

After pulling the change on the Mac, run each command separately from the checkout root. Requires Python 3, Git and the normal Cargo build environment. Follow the numbered prompts. Read back the short final lines, not a file.

**Control:** `scripts/mac/check-control.sh`

1. Builds the locked CLI, clones the checkout locally without hardlinks into a temporary folder, then opens two windows with separate homes, config, runtime, data, cache and state. Notifications are off.
2. When both load, press Return in the terminal. Do not click either window. It reads both states, sends Graph to A, reads both again and checks A's event stream. It repeats with B as target. The replies must match the launched PIDs, the target must change to Graph, the peer must keep its visit and the events must be nonempty and only from the target.
3. It stops its own windows and deletes the temporary folder. Sample pass and failure:

```text
A ok
B ok
RESULT: PASS
```
```text
A peer
RESULT: FAIL A-peer
```

**Swipes:** `scripts/mac/trace-swipes.sh`

1. Builds and clones as above. Note the original Swipe between pages setting, set it to two fingers, and open the isolated demo with tracing enabled. Visit Board → Timeline → List.
2. Focus the window for each prompt, swipe, let motion finish, then press Return in the terminal. The script separates attempts by two seconds, reads only newly appended trace lines and compares history positions and tabs. Board appears as Dashboard in the wire output.
3. Back twice, Back at the start, Forward twice, then cancel Back. Expect Timeline, Board, Board, Timeline, List, List. One matching Navigate down is required for each completed swipe, including the endpoint. Scroll alone is not a completed swipe.
4. Test Graph momentum, the project strip if present, then Back with the setting off. These extra probes report live and affect the result. Restore the setting, including if you interrupt the run. Check keyboard and optional mouse navigation, scroll/selection restoration and branching by eye. Report any visual mismatch separately; those manual observations do not affect the automatic verdict. Do not submit actions.
5. The summary repeats the six core attempts and gives the first failure code, if any. The window and temporary files are removed. Example pass and failure:

```text
back1 ok
back2 ok
back3 ok
forward1 ok
forward2 ok
cancel ok
RESULT: PASS
```
```text
back1 ok
back2 ok
back3 none
forward1 ok
forward2 ok
cancel ok
RESULT: FAIL back3-none
```

## Evidence and review

Reviewed the six changed files against `34672225a513a1627368135e02a238eb3e3cafe9` in this session. `git diff --check` passed.

### Standards

No open findings. Two executable sh wrappers call a standard-library Python driver. Pure verdict functions and the travel table are separate from process and terminal I/O. The gate adds one discovery line, no relaxation. ShellCheck is not in this gate; the unconfigured shim failed initially, then `mise x shellcheck@0.11.0 -- shellcheck scripts/mac/*.sh` passed.

### Spec

No open script findings. During implementation corrected conditional prompt numbering and made the live gesture signal explicit alongside the actual history delta. `python3 -B -m unittest discover -s scripts/mac -v` passed all three tests, using input-replay trace samples and synthetic wire states/events. Cases cover wrong PIDs, peer movement, missing target change, empty/mixed events, direction, duplicates, skipped steps, endpoints, missing delivery, scroll only, cancellation, disabled input and Graph travel. Both entry points built on Linux and exited 1 with `The window check requires macOS.` and `RESULT: FAIL macOS` before launch.

### Risk

No open findings. No changes to product code, storage, wire formats or public APIs. Level 4 isolation check: ran the actual Python driver functions against temporary CLI stand-ins, asserting HOME/runtime matched each child working directory, replaying both prompt flows and checking each launched PID was gone afterward. Output: `simulated flows and cleanup OK`. Local clone also succeeded. This is not evidence of native window behavior. Main checkout `docket check`: valid, no errors, 39 unrelated ticket warnings.

## Final Linux gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 on the exact staged content committed above. Log: `/tmp/docket-macchecks-gate.log`. Selected output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (953 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.239s

OK
...
----------------------------------------------------------------------
Ran 3 tests in 0.000s

OK
```

## Not verified

No Mac desktop or hardware run. Native builds, window startup and targeting, real event isolation, gesture delivery, cancellation, preference changes, content panning, history restoration and mouse/keyboard behavior still need the owner checks. No browser or preview applies. The swipe trace diagnoses delivery; it does not implement translation or prove owner-action replay safety on hardware. Keep both tickets pending owner evidence.
