# Pictures range label: docket-xg4.45

The Pictures footer counts a row when any of its card shows. The bottom gutter does not count. The label still says `Showing A–B of N`. The layout and the set of pictures requested for loading did not change.

`crates/docket-window/src/pulls/images/browser/list.rs` uses GPUI's virtual row range for image demand and excludes a gutter-only first row from the footer range. The cutoff uses the same gutter length as the row layout.

## Native captures

Captured: ee315abde84c1a911913ab500533006d19424a64 57eda88e7d056ec65674debed31c407a42a48a5b

Visual change: docket-xg4.45/end-658-light: The footer reads Showing 8–10 of 10 when only rows 8–10 are visible.
Visual change: docket-xg4.45/middle-658-light: The footer reads Showing 4–7 of 10 when rows 4 and 7 are partly visible.
Visual change: docket-xg4.45/end-1198-dark: The footer reads Showing 8–10 of 10 when only rows 8–10 are visible.
Visual change: docket-xg4.45/middle-1198-dark: The footer reads Showing 4–7 of 10 when rows 4 and 7 are partly visible.

[Capture manifest](evidence/manifest.json). Both builds used the same made-up 10-row fixture in private headless Sway. The crop includes the Pictures list and footer, not the tab bar. The fixture supplied images and scroll positions but did not override the range calculation. No fixture code entered either commit. No private Sway or Docket process remains.

### Differing pixels against the approved pictures

| Change | Crop | Before vs. approved Before AE | After vs. approved After AE |
| --- | --- | ---: | ---: |
| `end-658-light` | 658×823 | 0 | 0 |
| `middle-658-light` | 658×823 | 0 | 0 |
| `end-1198-dark` | 1198×895 | 0 | 0 |
| `middle-1198-dark` | 1198×895 | 0 | 0 |

`magick compare -metric AE` found no differing pixels against the approved option. Comparing the new Before and After captures, only the first range digit changes in the end views. The middle views are unchanged. The approved PNGs are in `evidence/picked/`, read from the exact cached `pr-assets` commit named by the question.

## Regression tests

- Red (`t74d`): `cargo test -p docket-window --locked --offline marked_pull::many_pictures::picture_range_label` failed all three new tests. The end showed `7–10` instead of `8–10`. The middle already showed `4–7` with card content visible, but scrolling into row 4's gutter left `4–7` instead of `5–7`. The one-pixel boundary test failed on the same gutter-only count.
- Green (`t74m`): `cargo test -p docket-window --locked --offline marked_pull::many_pictures::` passed all four tests, including the existing open-comparison and approval check. The exact-boundary test also caught a temporary mutation that counted contact with no visible card pixels (`t74g`).

## Review notes

**Standards.** No open Critical or Important findings. The first gate caught disallowed pixel arithmetic. The follow-up uses the offset within the first virtual row with no lint suppression. The gutter length has one source, and the existing test-only hit marker observes the actual footer string. No new UI state or transitions.

**Spec.** No open Critical or Important findings. The native captures and window tests cover the end, two partly visible cards, and padding-only visibility. The footer wording, row layout, image demand, and other lists are outside the change. No browser check was requested for the native app.

**Risk.** Not required. No changes to persistence, wire formats, public APIs, shared configuration, or concurrency.

## Gate and commits

- `c74bc9bee8346792971b579e788dc7af3080c270` adds the range change and regression tests.
- `57eda88e7d056ec65674debed31c407a42a48a5b` changes the geometry calculation to pass the arithmetic lint.

From `~/dev/utils/docket`, the final gate command was:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.45 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list contains only `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Terminal `t74p` exited 0 on `57eda88e7d056ec65674debed31c407a42a48a5b`:

```text
check_gate docket-xg4.45: ok
gates fix/docket-xg4.45-range-label: ok
```

`gates.json` records the passing head. The first gate failure is in `gate-fail-1.log`. `docket check` returned valid with existing ticket warnings. The worktree is clean. No remaining build work or open findings. Publication and installation remain with the coordinator.

No interactive test agents were started. Finished build and check terminals: `t747`, `t748`, `t749`, `t74b`, `t74c`, `t74d`, `t74f`, `t74g`, `t74h`, `t74j`, `t74k`, `t74m`, `t74n`, and `t74p`.

## Try it

Open `evidence/end-658-light-before.png` and `evidence/end-658-light-after.png`. Compare the footer under rows 8–10: only the first number changes. Open `evidence/middle-658-light-after.png` to see the footer count both partly visible cards.

In the updated native window, open a pull request with ten Pictures changes. At the pictured viewport size, scroll to the end. Only rows 8–10 are visible, and the footer reads `Showing 8–10 of 10`. Scroll partway back and check that a clipped card counts until its last visible pixel disappears.

There is no browser preview unit, URL, or database for this native check. The fixture seeded the list in memory using a private Sway session. No browser walkthrough JSON or video was produced. The eight PNGs and manifest are the recording evidence.
