# docket-xg4.26: Caption strip integration

Merged both announced integration tips without rebasing. The branch is at `22f395b01df9fb8bbfeae5ac6b97d40fa5e58471`. Nothing was pushed.

## Conflicts and resolutions

Merge `46d38f8daffecd9df959a34c271148e3d2fa6957` brought in `671c40a015c4ab38f7aec37f91845e89d9dcfa1c`:

- `crates/docket-window/src/graph.rs`: kept #440’s status words on cards wide enough to show them. Below 65%, the Caption strip card still shows just the ID and the shared status mark, with a bottom rule. The merged legend keeps Stalled.
- `crates/docket-window/src/graph/breadcrumb.rs`: kept the two-row Caption strip and compact mark-and-number counts, using #440’s shared status order, colors, and words for the counts and tooltips.
- `crates/docket-window/src/graph/diagram.rs` merged automatically but needed a Stalled arm in the attention ranking. Stalled does not displace Blocked, Building, or Ready. It participates in the first-column fallback like any other card in that column. The fallback test covers Stalled in and outside the first column.

Merge `22f395b01df9fb8bbfeae5ac6b97d40fa5e58471` brought in the docs-only update `3abd2c9bd2920d79f2aa452cbf8727119356c74b` without conflicts.

## Evidence

Captured: 3abd2c9bd2920d79f2aa452cbf8727119356c74b 22f395b01df9fb8bbfeae5ac6b97d40fa5e58471

Fresh native captures at `builds/docket-xg4.26/evidence/compare/<change>/{before,after}.png`, made with the fictional 40-ticket Harbor fixture in private headless Sway at 1× scale:

| Change | Before | After |
| --- | --- | --- |
| `open-658` | 39%, clipped title | 65%, full title, all four attention cards centered |
| `open-1198` | 47%, clipped title | 65%, full title, all four attention cards centered |
| `fit-658` | 39%, outlined cards | 39%, all 40 IDs, bottom rules, lighter edges |
| `fit-1198` | 47%, outlined cards with titles | 47%, all 40 IDs, bottom rules, lighter edges |
| `small-658`, `small-1198` | 100%, ID and title visible | 100%, ID and title visible |

All 12 PNGs have the expected dimensions. OCR reads `Restore the North Harbor Weather Network` at both widths. Fit used `docket ui send reset` in the native capture; the rendered GPUI tests click Fit.

Compared with the picked images, the 658 px opening map crop is pixel-identical. Row two now has the Stalled count from #440, which moves the zoom group right but keeps it beside the counts. At 1198 px, the wider shared legend puts the drag hint on a second line in **both** the new baseline and the after shot. The cards sit about 18 px higher than in the pick, still centered in the available canvas. The narrow opening still crops peripheral cards as approved. Symbol-only counts still need the legend or tooltip, and Fit’s bottom rule is a quieter click cue than an outline. No adjustment to the pick was made. Light and high-contrast appearances were not recaptured.

## Review

- **Standards: ready.** Shared `Status::DISPLAY_ORDER`, `label`, and theme methods replace the old local vocabulary; no lint exceptions. Camera framing remains separate from the existing input state machine. No open Critical or Important findings.
- **Spec: ready.** The rendered tests cover the opening floor and 10 px ID boxes, centered attention, the title and toolbar, clicking Fit at both widths, and the small epic. #440’s status words remain at readable card widths and its five-state count, legend, and Stalled mark are covered by the existing rendered status test. No layout algorithm, pager action, or split width change. No open Critical or Important findings.
- **Risk: ready.** No wire format, persisted settings, or concurrency changes in the Graph diff. The passing workspace gate includes the wire zoom-step test, the rendered Back/Forward check for fitted zoom and pan, and the rendered #440 status test. No open Critical or Important findings.

## Gate and remaining work

From `~/dev/utils/docket`, ran this command once on the final successful attempt. The gate itself ran in `~/dev/utils/graphbig`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.26: ok
gates feat/docket-xg4.26-graph-large-epics: ok
```

Exit 0 in `t4h1`, at HEAD `22f395b01df9fb8bbfeae5ac6b97d40fa5e58471`. `git diff --check 3abd2c9b...HEAD` passed; offline `docket check` returned `valid: true`, zero errors. The old fixed-base whitespace check flags Markdown line breaks in the incoming `docket-xg4.34` and `docket-xsb` reports; the current-base check flags nothing in this branch’s changes.

`t49g` was canceled when its base was superseded, `t4bz` was cut off by the reboot, and `t4dd` timed out waiting for a slot before running a check (`gate-fail-2.log`). The passing retry used the same gate with longer timeouts and still took a normal slot. Both native capture terminals (`t4bh`, `t4bv`) exited. The first after launch used a stale binary from the shared target path; rebuilding the two local packages corrected it. The fresh after set came from the rebuilt head binary. No child agents or scratch windows remain.

The gate receipt observed a later tracking tip, `88e64ddc9a5a57ef6fc61a961a9bbc6fe5f72c7d` (#460, PR gate carry). That tip is not in this HEAD or the capture pair; the last coordinator-directed merge was `3abd2c9b`. Coordinator to decide publication against the newer tip. Fit’s existing 25% minimum remains unchanged; an epic too large at that scale still needs panning.

## Try it

From a Wayland terminal run `python3 ~/dev/utils/graphbig/.pi/try-graph-fit.py`. It seeds the fictional Harbor repo and uses the worktree binary with separate config, runtime, and state. Check the full title and two Building/Blocked pairs at 65%; click **Fit** for the 40 IDs and lighter edges; click **Next epic** for the 100% single-ticket view. Close the window to clean up the fixture. Browser preview, URL, database, walkthrough, and recording: not applicable to this native window.
