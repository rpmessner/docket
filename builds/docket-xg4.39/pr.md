## Summary

Tickets: docket-xg4.39
Design: docket-xg4.39 docket-q-02f84e99efff88bc b0cb207a69b8a63f0b91ea488258ad4c2753c673e9512d90047b968d18d17715 Leading
Visual change: docket-xg4.39/one-dark-1198: The slashed server replaces the regular one, and the full machine name fits.
Visual change: docket-xg4.39/one-light-658: The compact tab shows the slashed server and full machine name.
Visual change: docket-xg4.39/several-dark-1198: Ash, Elm, and Fir fit in the machine strip without visible status text.
Visual change: docket-xg4.39/several-light-658: All three compact tabs fit with the Leading marks.
Visual change: docket-xg4.39/tooltip-dark-1198: Hovering the offline tab shows “Unreachable.”
Visual change: docket-xg4.39/tooltip-light-658: The same tooltip appears on the compact light tab.

The offline tab has the same 15 px leading icon slot as the reachable tab. “Unreachable” moves from inline text to a tooltip on the whole tab. The accessible label, reachability rules, and selection behavior are unchanged.

## Try it

Open Docket with a paired machine offline. Its tab shows a slashed server icon where the server icon was, with no "Unreachable" text; hover the tab and the tooltip says "Unreachable". With three offline machines, all their tabs fit in the strip.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 6fdec0faa2c67511acc97a439cdcbdccf21ac795

[Manifest](evidence/manifest.json): six pairs from native private headless Sway, using the approved made-up names, pointer coordinates and crops. The tooltip baseline uses the old tab under the same hover, with no tooltip. Final captures were repeated at the committed head.

### Differing pixels

None. `magick compare -metric AE` returned 0 for every final After against its approved Leading PNG. Every Before also returned 0 against the corresponding design baseline.

| Change | After AE | Before AE |
| --- | ---: | ---: |
| `one-dark-1198` | 0 | 0 |
| `one-light-658` | 0 | 0 |
| `several-dark-1198` | 0 | 0 |
| `several-light-658` | 0 | 0 |
| `tooltip-dark-1198` | 0 | 0 |
| `tooltip-light-658` | 0 | 0 |

- **Red:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --offline offline_machine` failed both new rendered tests. At 658 px, Ash was 128 px offline vs. 50 px reachable; hovering `work_mac` did not show the tooltip.
- **Green:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --offline` passed 1,057 tests, including both regressions and the existing selection and More-menu tests.
- **Accessibility:** The private Linux AT-SPI probe read a page tab named `archive-mirror-west-studio Unreachable`. Spoken output was not checked with a screen reader. Initial AT-SPI attempts failed to configure the isolated bus; the final probe used its own daemon with accessibility enabled and exited 0.
- **Ticket check:** `docket check` in the main checkout returned `valid: true`, no errors, and existing queue warnings. `git diff --check` passed.

- **Test fixture:** a narrower offline tab leaves room on the 1198 px project bar, so one existing More-menu test now uses 1100 px. It still opens both hidden projects from More. No project layout code changed.

## Merge Danger

**Door:** two-way

**Blast Radius:** machine-tabs

One tab state; the accessible label and reachability rules are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
