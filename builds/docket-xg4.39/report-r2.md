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

## Evidence

Captured: be9deae9899fab3ef73b23dd4bbf610a43538ae1 a939c2b2e0a077cade3f25acc01e857a53710575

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

## Review notes

- **Standards — Ready.** Reviewed the five-file diff against `be9deae9899fab3ef73b23dd4bbf610a43538ae1`. The mark uses the existing icon registry, theme token and size; hover uses the existing tooltip lifecycle. No new production state, dependencies or lint exceptions.
- **Spec — Ready.** The old fixed 1198 px More-menu fixture no longer hid both projects once the machine strip got narrower. With coordinator confirmation, the fixture now uses 1100 px and still asserts that both hidden projects open from More; no project layout code changed. The stock pointer anchor can cover the bottom of the machine tab or part of the next row, as in the approved pictures. It stays as picked.
- **Risk — Not triggered.** No persistence, wire format, public API, shared configuration or concurrency changes.

## Final gate

From the main checkout, Herdr `t75x` ran:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.39 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-xg4.39: ok`, `gates fix/docket-xg4.39-offline-icon: ok`. Exit 0. The exact gate list has one command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. [Receipt](gates.json) pins passing HEAD `a939c2b2e0a077cade3f25acc01e857a53710575`. The receipt observed newer `origin/main` `679b574191c8939b34a607dca786712578865c73` (gate-slot ordering only; no docket-window diff since the capture base). The Before is still the branch base required by the brief.

No remaining code work. Nothing pushed or merged. No test agents, only exited command terminals `t74v`, `t74z`, `t751`, `t753`, `t754`, `t756`, `t757`, `t758`, `t759`, `t75c`, `t75f`, `t75h`, `t75x`, and `t75z`. No scratch Docket window remains.

## Try it

Open the six native Before/After pairs in the manifest now. Once the coordinator installs the build, open Docket with an offline paired machine and hover its name: the status word should be absent until hover, and the leading server should be slashed. Docket is a native window; this brief has no browser check, so there is no preview unit, URL, database seed, browser walkthrough JSON or video.
