# docket-dnc.25 — Answer feedback

Local commit `6b508bc3310dbfbe0d739ff95f1e06198df8a8ee` on `feat/docket-dnc.25-answer-feedback`, base `e561acdaeb1d1b64b48a8a3db687b9bc90b1f4aa`. Hooks passed. Not pushed. Ryan’s two-answer check remains open.

Clicks and `ui send answer` write first. The same card keeps its title and measured height, switches to a green border and a ✓ receipt, then fades and collapses including its spacing. The count turns green at collapse. **Not now still counts as waiting** per spec §Questions; it highlights without decrementing and returns to the deferred group. A failed write keeps the controls and shows the error on that card. Delivery runs separately; the saved card retains its delivery notice and retry action.

## Presentation states

| From | Event | To | Effect |
|---|---|---|---|
| Open | Recorded | Receipt | Hold 1,200 ms |
| Receipt | Elapsed | Leaving | GPUI ease-in-out height and opacity, 200 ms |
| Receipt | Reduced | Gone | Skip animation |
| Leaving | Finished | Gone | Remove temporary card |

All other pairs refuse. Each exit owns its original sort keys and a timer. A reload started before a local write retries; later reloads cannot duplicate a receipt in history. `ui state` returns `question_exits` keyed by ID (`Receipt` or `Leaving`), never answer text. GPUI exposes `reduce_motion()` but defaults false with no Linux setting wired here; `DOCKET_REDUCED_MOTION=1` sets it. No new dependency or protected change.

## Evidence

`/home/rpmessner/dev/utils/docket/builds/docket-dnc.25/evidence/` — `before.png`, `receipt.png`, `mid.png`, `after.png`. Scratch PID 2414864, repo `repo`, no terminal attached to any question. All scratch windows closed. Final captures show “Invite reviewers?” at y≈486 → 366 → 112 and count 3 → green 2 → 2. These are GPUI `ui shot` renders of the live snapshot, not compositor video. A still cannot prove motion smoothness or perceived timing. Capturing itself blocks the UI thread; use the live check below for feel.

The initial wide Wayland probe saw only the first animation frame before the deadline. GPUI’s `with_max_fps(60.)` uses timer-backed wakes; the final wide capture shows partial opacity and movement. Also corrected a stale “open” label and an early border shrink found in captures.

## Standards

Reviewed the eight-file diff against the base. No outstanding findings. `questions/feedback.rs` uses the repo machine and table test; effects run outside `step`. No lint exceptions. The isolated headless snapshot borrows and restores exits as it does the model.

## Spec

No outstanding code findings. Dispatch tests exercised a real Accept hitbox, immediate persistence, one log entry, half-height at 100 ms, stale-write refusal, reduced motion, and overlapping evidence/defer exits across store refreshes. Declined to judge subjective timing for Ryan; try two consecutive answers before closing.

## Risk

The additive wire map defaults to empty on older replies. Scratch `ui send answer` returned Receipt and `ui state` then returned Leaving and `{}`. Temporary exits reject repeat replies. No core record/schema change. GPUI frame cadence on other displays is unverified.

## Gate

`docket check` valid; `scripts/gate.sh` exit 0, 136 Rust tests passed, 0 failed (36 window). Log: `target/gate25-final.log` in the build worktree.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (134 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.228s

OK
```

## Try it

Run in Bash on the Hyprland desktop. This uses the built binary, a new Git repo, no asker, a private window socket/config/log and the current DP-2 workspace without taking focus.

```bash
(
set -eo pipefail
d=/home/rpmessner/dev/utils/docket-answered/target/debug/docket
q=$(mktemp -d /tmp/docket-feedback.XXXXXXXX)
mkdir -p "$q/config/docket" "$q/state" "$q/preview"
mkdir -m700 "$q/run"
cd "$q/preview"
git init -q
"$d" init --prefix demo
ticket=$("$d" new 'Plan the preview' --json | jq -er .id)
for title in 'Publish the preview?' 'Invite reviewers?' 'Include examples?'; do
  env -u HC_TERMINAL_ID "$d" question new --ticket "$ticket" --kind confirm --title "$title" --ask 'Should we include this in the next release?' --recommend Yes --evidence "$ticket"
done
printf 'repos = ["%s"]\n' "$PWD" >"$q/config/docket/config.toml"
W=$(hyprctl monitors -j | jq -er '.[]|select(.name=="DP-2")|.activeWorkspace.id')
case "$WAYLAND_DISPLAY" in /*) socket=$WAYLAND_DISPLAY;; *) socket=$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY;; esac
hyprctl eval "hl.exec_cmd('env -u HC_TERMINAL_ID XDG_RUNTIME_DIR=$q/run XDG_CONFIG_HOME=$q/config XDG_STATE_HOME=$q/state WAYLAND_DISPLAY=$socket DOCKET_REDUCED_MOTION=0 $d ui', { workspace = '$W silent' })"
echo "Scratch repo: $PWD"
)
```

In the **preview** window on DP-2, click Questions → Accept, then type a response on the next card and click Send answer. Look for ✓ Accepted, then ✓ Answered with your words, each followed by the next card sliding up. Try Not now on the third: it remains waiting. For reduced motion rerun with `DOCKET_REDUCED_MOTION=1`.
