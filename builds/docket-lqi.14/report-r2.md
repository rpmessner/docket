## Summary

Partial M11: second trace ready; keep docket-lqi.14 open. No swipe translation or change to history. Commits `29c3240`, `f25dca9` on `feat/docket-lqi.14-swipe-translate`. Clean worktree.

```text
AppKit current scroll + GPUI capture → compare window bubble and visit snapshots
Back / Forward / reversal / Graph / setting off → five rows + RESULT
```

The first check reports `scroll` for any captured scroll without a Navigate down. `scroll/+2` means the history position increased by two across the prompt, not two scroll events or proof the reversal caused travel. The old check sent List just before that sample. The new check keeps List in place through reversal. The original summaries omit phases, momentum, directions, deltas and recipient. GPUI folds MayBegin/Began together, maps cancellation to Moved and drops the momentum phase. M11 forbids guessing a distance threshold.

## Try it

Coordinator: run **macOS build** (`.github/workflows/macos.yml`) on the candidate first. Owner only, from the updated docket checkout on the Mac:

```sh
python3 -B scripts/mac/run.py detail
```

Follow the prompts in the isolated demo window. Expect Graph to pan and no history travel. Restore the original setting and send the last six lines even on FAIL. PASS means usable evidence, not working navigation.

## Evidence

- Before: all five completed gestures reported only `scroll`. After: a synthetic replay through the prompt loop printed five compact rows plus RESULT. Example: `back 11 BCE/SMEM+BCE x41:41 y-2 b2/2 h+0`.
- Read as setting/inversion, native/GPUI+momentum phase runs, signed peak:net horizontal and net vertical pixels, direct nonzero samples reaching bubble/captured, history delta. P/B/C/S/E/X = possible begin/began/changed/stationary/ended/cancelled; GPUI S/M/E = started/moved/ended. `-` absent, `?` unknown. Without a current native scroll the totals include any tail and RESULT fails. The Graph check measures stopped propagation on Graph, not the identity of every consuming widget.
- This decides whether a current AppKit scroll and preference are observable during dispatch and whether propagation separates free space from Graph. Missing native events or indistinguishable routing point to a deeper platform hook. Even a PASS does not prove safe AppKit swipe tracking. Still needed: tracking, exclusive scroller ownership and recorded translation tests including no action replay.
- `git merge origin/feat/docket-dnc.37.3-split-desk`: already up to date. `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0 after the review fix. 589 window tests passed. Final output: advisories, bans, licenses, sources OK; lint floor OK (68 entries, 6 crates); boundary OK; text guard OK (982 tests, 0 expectations); 10 guard and 9 Mac Python tests OK. `docket check` valid with unrelated ticket warnings. `git diff --check` clean.
- `cargo check --locked --target aarch64-apple-darwin -p docket-platform --features window` stopped before docket-platform: GPUI could not include `shaders.metallib` on Linux; runtime shaders likewise lacked `stitched_shaders.metal`. Standalone Darwin `rustc --emit metadata` on the final gestures.rs against the target GPUI, objc2 and AppKit metadata passed. Not a full Mac build. No hardware check, hosted run, window or child terminal started.

## Merge Danger

**Door:** two-way. Revert both commits.

**Blast Radius:** diagnostics. Mac window builds reference two already locked dependencies directly. Extra synchronous stderr writes can affect timing only while tracing.

## Review notes

Against `75fe1c4d00e4e142cb0870549e49fe04338ab02a`:

- Standards: no open findings. Safe AppKit reads stay in docket-platform; no lint exceptions.
- Spec: fixed an Important evidence gap where a missing current event discarded GPUI measurements. Regression failed before the fix, passed afterward. No open findings for the diagnostic branch of the brief. Hardware delivery and full M11 remain unverified.
- Risk: no persistence, wire, public API or input consumption change. Existing check tests and Linux gate passed. Actual Mac linking and preference changes during a running session still need verification.
