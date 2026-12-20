# docket-6wr round 3: refresh the top-bar comparison

## What changed

Merged `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-6wr-pair-screens` without conflicts. The only commit this round is the merge, `cb5865fb7b93a2ac4223fa6f862c8ce2b6190b9c`. No product edits or test expectation changes. The worktree is clean.

## Evidence

Captured: 793ad20291e89ba9098e58b966c2a83f140f1ef5 cb5865fb7b93a2ac4223fa6f862c8ce2b6190b9c

| Change | Before | After |
| --- | --- | --- |
| `docket-6wr/bar-1198-dark` | `evidence/before-bar-1198-dark.png` | `evidence/after-bar-1198-dark.png` |
| `docket-6wr/bar-658-light` | `evidence/before-bar-658-light.png` | `evidence/after-bar-658-light.png` |

Both `input_tests::topbar::design_r2_bar_capture` runs passed (one test per revision). After uses the checked-in fixture (`DOCKET_6WR_OPTION=A`). Before uses an archive of the integration tip with only the test fixture added, without the fake pairing peer. Both use `Request::Shot` with the same six projects and the repo request open.

I inspected all four images. Pixel comparison of each top bar against its current-tip before found changes only in the Pairing icon and waiting badge region. The Review button's right border is intact at 1198, and Add, Decline, and Not now are visible at both widths. Compared with the approved pictures, the current captures retain the icon and badge placement and inherit the current tip's selected-tab underline styling. The seven sheet pairs and both manifests are byte-for-byte unchanged.

## Review findings

- **Standards:** Reviewed the ticket delta within `273a7b1e..HEAD`, excluding unrelated changes already in the integration tip. The merge has no resolution edits; the pairing module is byte-identical to round 2. `git diff --check 793ad202..HEAD` passes. Carry-over: `pairing_open` and `pairing_open_local` hydrate persisted states by assigning `State` directly in `crates/docket-window/src/pairing/sheet.rs:108` and `:221`, outside the ceremony table. No change this round.
- **Spec:** The two refreshed renders match the picked collapse behavior. No further user-visible changes from the merge were found in the top-bar pairs. No sheet states or real two-machine ceremony were retested this round.
- **Risk:** The ticket delta touches only `docket-window`; no protocol or wire schema changes. The production exchange remains unavailable pending `docket-6sw`. Before enabling real pairing, verify approving-side unpair with the actual key provider: `crates/docket-window/src/pairing/sheet.rs:181` uses `UnavailableKeyProvider`, whose `destroy` is a no-op (`crates/docket-core/src/pull/signed/crypto.rs:136`). These captures do not prove key deletion or peer revocation.

## Final gate

From the main checkout:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6wr --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0:

```text
check_gate docket-6wr: ok
gates feat/docket-6wr-pair-screens: ok
```

`gates.json` records the exact capture SHAs and exit 0. `docket check` returned `valid: true`, no errors, and unrelated ticket warnings.

## Remaining work

Coordinator publishes the two pairs and handles close-out. Nothing pushed or published from the build session. Command terminals `t32h` (after), `t32k` (before), and `t32n` (gate) have all exited. No child agents or scratch windows started.

## Try it

No browser preview or walkthrough applies to this native Rust window recapture. Open the four PNGs in `builds/docket-6wr/evidence/` to compare the two bars with the repo request open.
