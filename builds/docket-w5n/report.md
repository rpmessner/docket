# docket-w5n: partial report before merging #506

The fix is in `a0fce3da1a56b19a5f5ebd171f9bc217829ef3c3`. The popup no longer dismisses on a precise scroll event with less than one logical pixel of movement on both axes. Meaningful outside scroll still dismisses immediately.

The new List input test failed before the fix with `subpixel scroll dismissed the List row menu`. After the fix, both new input tests and all 49 menu tests passed.

The full gate passed formatting and Clippy, then stopped at the baseline failure `tests::host_protocol_stays_in_forge`. See `gate-fail-1.log` beside this report. No passing gate receipt was produced for this head. The coordinator was notified and asked for a rerun after merging #506.

## Review notes

- Standards: no findings. The patch changes an input guard, not menu state or placement; the tests dispatch real window input.
- Spec: no findings at the event seam. The Mac hardware event sequence was not verified. Risk axis not applicable: no change to persistence, wire formats, public APIs, shared configuration, or concurrency.

## Try it

After install on `work_mac`, open List and two-finger click at 20 spots along different rows, including near Age and Changed and on bottom rows. The menu should stay open until you choose an item or click away. A deliberate two-finger scroll outside an open menu should still close it. This live trackpad check was not run by the build.
