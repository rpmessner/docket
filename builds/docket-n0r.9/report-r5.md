# docket-n0r.9: waiting on the main dependency fix

No new commit after the round 4 merge. Local tip `c343238be09185c380baf4baf14f1ae24fa88cf4` merges PR tip `79f7d3f597b427c8da3ed54b7ff3147775cd9ba8` with cached main `0d061683ebaf2460c65cac62e08e16584f37658c`. Both sides of all three conflicts were retained. The merge also fixes a lost Install setting when the other machine independently changes Review. Its regression test failed before the fix and passed after it. Nothing was pushed; the worktree is clean.

Captured: 0d061683ebaf2460c65cac62e08e16584f37658c c343238be09185c380baf4baf14f1ae24fa88cf4

The [manifest](evidence/manifest.json) lists five fresh native before/after pairs and the neutral failure extra. All six after captures are byte-identical to round 3. Native clicks confirmed Keep leaves the other question open and Try again publishes an offline save. See [round 4](report-r4.md) for the mockup comparison, review findings, and test details.

## Try it

Run `python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only here-only-1600` and run the native-window command it prints. In Projects, open the gear for `music-app`, then **Set up the repository**. The panel offers two commands to copy, not run; Escape returns to settings without writing them. This is an isolated native fixture, not a browser preview.

## Blocked gate

Terminal `t99t` exited 1. Formatting, Clippy, no-desktop, and all workspace tests passed. `cargo deny` failed on [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724) for transitive `zbus` 5.19.0 and 6.6.0, unchanged from both merge parents. The later gate checks did not run. [Full gate log](gate-fail-3.log). No advisory exception was added.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The coordinator confirmed `docket-geg` is fixing the dependency on main. Waiting for the next merge round before rerunning the same gate. There is no passing receipt for this tip.
