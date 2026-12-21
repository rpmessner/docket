# docket-el0 round 6: final Mac captures

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 d3c34324373c5e56bc652efdd1d19b07c82c11ea

The owner approved transferring these six crops under `docket-q-67a92faa76bbe2b1`. The work_mac notes record dark appearance and the exact frozen revisions above. I opened all six pictures and validated the three `builds/docket-el0/evidence/manifest.json` rows against the replacement PNGs. The paths did not change: every manifest path resolves to one of the final 224 × 200 PNGs under `builds/docket-el0/evidence/mac/`.

| Change | Before | After |
| --- | --- | --- |
| `docket-el0/dock-badge-3` | No badge | Red badge `3` |
| `docket-el0/dock-badge-99-plus` | No badge | Red badge `99+` |
| `docket-el0/dock-badge-cleared` | No badge | No badge, byte-identical to before |

The crops use scratch data. They contain the Docket icon and immediate background, with a tiny gray mark at the far left edge and no identifiable other app. The capture notes say Command-Tab was not checked. Do not claim the switcher shows the badge. These crops supersede the 240 × 216 images documented in `report-r5.md`.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-el0 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-el0 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Both commands exited 0 with `check_gate docket-el0: ok` and `gates feat/docket-el0-dock-badge: ok`. The second reused the receipt at `d3c34324373c5e56bc652efdd1d19b07c82c11ea` against `b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034`. Terminal `t59x` exited. `docket check` returned `valid: true`. The worktree remains on the capture head; no code commits or integration merges were made in this round.

## Review and publication

- Standards: The manifest has three unique change keys and six distinct existing paths. Each file has a PNG signature and the expected dimensions. No product code changed in this round.
- Spec: The Dock evidence covers `3`, the `99+` cap, and clearing at zero. An attended Command-Tab check is still outstanding.
- Risk: The final Mac evidence and full gate pin the same revision pair. Keep the target frozen for publication. The coordinator should put the `Captured:` line above under Evidence in `pr.md`, add a `Visual change:` line for each manifest key, and remove the older claim that Command-Tab shows the badge. I did not edit `pr.md` or publish.

## Try it

Open the final Mac pairs under `builds/docket-el0/evidence/mac/` to inspect the three Dock states. This is native macOS evidence; there is no browser preview, walkthrough, or recording. Command-Tab has no capture.
