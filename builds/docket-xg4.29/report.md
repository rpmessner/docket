# Footer scope mockups · docket-xg4.29

**Recommend Capacity together.** It puts the two all-projects figures next to each other and keeps the named repo share behind a divider in the same capacity group. Repo by coordinator moves the share beside the epic Start button, where it can read as an epic-specific count. Compare the two 658-light epic images to make the pick. The other 14 pictures are shared context or before shots, not additional choices.

| Change key | Option | Deciding image |
| --- | --- | --- |
| `footer-layout` | Capacity together (recommended) | `epic-658-light/capacity-together.png` |
| `footer-layout` | Repo by coordinator | `epic-658-light/repo-by-coordinator.png` |

Design pack and local images: `builds/docket-xg4.29/evidence/`. Publisher input: `~/dev/utils/docket-xg4.29/.pi/design/docket-xg4.29/`. The named spec ref was absent; the approved spec was available in `8c504139:docs/specs/footer-scope.md`. I found no separate design pack in that commit; this round's pack is `evidence/design-pack.md`.

**Interaction with xg4.37.2:** The owner picked **Count Stalled tickets**. Both layouts show `2 stalled` with the Stalled color and bars, and the filtered destination shows those two tickets. The footer ticket adds the outlined action, hover, tooltip and route; it does not ask to count Work approvals ledger problems. Keep the future button count and List result on the same Stalled predicate.

## Evidence

Repo, 1198 dark — before, Capacity together:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/repo-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/repo-1198-dark/capacity-together.png?raw=true

Repo, 658 light — before, Capacity together:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/repo-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/repo-658-light/capacity-together.png?raw=true

Epic, 1198 dark — before, Capacity together:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/epic-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/epic-1198-dark/capacity-together.png?raw=true

Epic, 658 light — before, Capacity together, Repo by coordinator:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/epic-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/epic-658-light/capacity-together.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/epic-658-light/repo-by-coordinator.png?raw=true

All projects, 1198 dark, Live — before, Capacity together:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/all-projects-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/all-projects-1198-dark/capacity-together.png?raw=true

All projects, 658 light, Start — before, Capacity together:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/all-projects-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/all-projects-658-light/capacity-together.png?raw=true

Global address tip, compact limit tip, and Stalled List destination:

Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/global-tip-1198-dark/capacity-together.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/limit-tip-658-light/capacity-together.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f4fa5a448905268fbbf5f09a12a213b77a95f898/docket-xg4.29/list-stalled-1198-dark/capacity-together.png?raw=true

## Review notes

- **Standards:** Reviewed the prototype changes against `510bee7d` and isolated them from the integration update with `git diff dc42cf17...HEAD`. The render seam is under `#[cfg(test)]`, the capture is ignored by default, and only temporary fixture repos get seeded. No Critical or Important findings. No product code or API is being released.
- **Spec:** The first render clipped the narrow epic row. The fixed pictures use the existing `Covered` fallback, preserve both full Start actions and fit the compact controls. The pictures retain the scoped repo share and Stalled count where the before footer had a repo context. No open visual blocker. The destination shows the real List with the existing filter set; the prototype does not wire a new product click path or test actual launches, menu choices, other coordinator states or the unset/unknown cases.
- **Risk:** Not triggered by the prototype diff: no changes to persistence, wire formats, public APIs, shared config or concurrency.
- **UX:** Both options were reviewed on the rendered pictures. The recommendation rests on proximity: the repo figure reads beside the other capacity figures, not as a detail of Start. The pack records the remaining compact-tooltip discoverability and keyboard checks for implementation.

## Verification

Prototype commit `c8670a5a`; final checked HEAD `7ee3dfc0683dd65cd148ed655183652641fdd8c8`, including the announced cached integration tip `dc42cf17`. The brief lists no product gate for this design-only branch. Verification commands from the design worktree:

```sh
/usr/sbin/mise exec -- cargo fmt --all --check
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 CARGO_PROFILE_TEST_DEBUG=0 DOCKET_FOOTER_PICTURES="$PWD/.pi/design/docket-xg4.29" /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::footer_scope_prototype::render_pictures -- --ignored --nocapture
```

```text
test input_tests::footer_scope_prototype::render_pictures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 940 filtered out; finished in 6.20s
```

`docket check` in the main checkout returned `valid: true` with existing warnings. I inspected the rendered footers, confirmed all 16 distinct PNGs are 1198×684 or 658×684 as named, and matched every published blob byte for byte. No preview, browser check, or scratch GUI window. No child test agents. Finished command terminals for retirement: `t47f`, `t47t`, `t47w`, `t47z`, `t482`, `t485`, `t486`.

Remaining: the owner chooses a layout in `docket-q-ba6132e0ed038bd0` before implementation. The coordinator recommended Capacity together. No product branch was pushed or published.
