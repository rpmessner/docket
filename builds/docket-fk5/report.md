# docket-fk5 — footer mockups only

## Options

Both options cover `footer-658`, `footer-1198` and `other-failure-658`. Today is the baseline at each footer width.

- **retry** — Retry without `--pair`. The plain repo coordinator is available via Focus. A quiet line says “Chat not started: update coordinator-start for paired sessions.”
- **update** — Start nothing. Keep Start coordinator and show “Update coordinator-start: it does not support paired sessions (--pair).”
- **Other failure**, identical in both: show the diagnostic “coordinator-start: error: unrecognized arguments: --focus” instead of usage.

## Evidence

Folder: `~/dev/utils/docket-fk5-round/.pi/design/docket-fk5/`. Whole-window `Request::Shot` captures with `capture_motion` set and restored. The baseline clicks Start against an isolated exit-2 stub. Proposed outcomes use fixture state, not a real launcher.

**Overlap check:** Inspected all eight at full size. Today at 658 the usage and coordinator status both truncate; at 1198 the usage fits but omits the reason. No overlap in either baseline. The proposed second line fits in full and clears Start/Focus, running count, build limit and pane edges. Composition: balance, spacing, rhythm and grouping pass for both options. The footer takes 22 more pixels of height.

### footer-658 — today, retry, update
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-658/today-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-658/retry-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-658/update-658.png?raw=true

### footer-1198 — today, retry, update
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-1198/today-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-1198/retry-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/footer-1198/update-1198.png?raw=true

### other-failure-658 — retry, update
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/other-failure-658/retry-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/04a71546f031d0625a79e6f1e945be44e4d2e073/docket-fk5/other-failure-658/update-658.png?raw=true

## Review notes

Reviewed `a1f600556c49e212c5ca2f5e350bfed732de1907...db2606afbe3cdc7690d9b567810ad127ef2e98b9`. Throwaway prototype only. Do not merge.

- Standards: no findings. Test-only renderer and isolated fixture; no protected files changed.
- Spec: no findings. All requested comparisons present. The shared diagnostic was rendered once and saved under both names.
- Risk: no production persistence, wire, API, shared config or concurrency changes. No child terminals or scratch windows opened.

## Final checks and remaining work

`input_tests::wake::fk5_footer`: 1 passed, 0 failed, 613 filtered out. All eight SHA-256 checks passed after rerender. All eight PNGs compared byte-for-byte equal to the pinned Git blobs. `git diff --check` clean. Main checkout `docket check`: valid, no errors, five unrelated claimed/nothing-running warnings.

Next: owner picks an option. Launcher behavior and regression tests belong to the subsequent product build; neither implemented nor verified here.
