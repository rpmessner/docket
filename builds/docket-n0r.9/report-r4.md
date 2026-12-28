# docket-n0r.9: integrate main

Local merge `c343238be09185c380baf4baf14f1ae24fa88cf4` joins PR tip `79f7d3f597b427c8da3ed54b7ff3147775cd9ba8` and cached main `0d061683ebaf2460c65cac62e08e16584f37658c`. No fetch, push, or PR merge. Review base: `ba5498a30834db773d2bd0acc1049355d15c9e12`.

The conflict resolutions preserve both the settings-sync and model-defaults CLI arguments, the sync module and shared settings-directory constant, and both sets of window input tests. Main added the Install setting; the sync merge now includes it alongside the existing settings. Without that change, an offline Review change on one machine could overwrite the other machine's Install change. No settings schema, owner checks, or repository path changed in this round.

## Evidence

Captured: 0d061683ebaf2460c65cac62e08e16584f37658c c343238be09185c380baf4baf14f1ae24fa88cf4

[Round 4 capture manifest](evidence/manifest.json): five matched pairs and the neutral failure extra. Fresh native captures use the same data, theme, and crops (1600×640 or 800×640). Every after PNG is byte-identical to its round 3 counterpart; the before binary was rebuilt from the newer main. In the native window, Keep applied the chosen Approve value and left the Review question open; Try again sent the offline save to laptop.

| Capture | Comparison with option A |
| --- | --- |
| `synced-1600` | Bold green-dot status beside History, no banner. The native Approve control uses radio rows rather than a select. |
| `here-only-1600` | Amber banner, bold amber title, matching badge dot, and Set up the repository on the right. It opens copy-only instructions. The button and radio rows are taller than the mockup controls. |
| `disagree-1600` | Orange banner and bold status count. Each question shows both machines, both values, and Applies now (Using in the mockup). The native label is Approve rather than Approve before merging. Native controls leave less checklist above the fold. |
| `here-only-800` | Dark amber banner with Try again on the right and offline retry copy. Native uses the Approve pane and All steps instead of two columns. |
| `disagree-800` | Dark orange banner with both questions and their Keep buttons visible. The status count fits beside History. Native uses All steps and a single pane; the full checklist scrolls below. |

The native views keep the shipped Back control, template summary, grouped steps, chrome, and footer. The fixture uses `music-app`, `studio`, and `laptop`; it does not seed the mockup's other projects, custom step, or running builds. The neutral amber failure extra has no mockup equivalent.

## Review notes

- **Standards:** Both sides of all three conflicts are retained. `git diff --check` reported no issues. Warnings-denied workspace Clippy passed. Focused workspace settings tests passed (82 core and 26 window), as did the CLI contract, guard, and settings integration suites (19 tests).
- **Spec:** `repository_setup_copies_commands_and_escape_returns_to_settings` and the two model-defaults picker input tests passed. The focused settings run covered the two-machine merge, offline save and retry, merge-time refresh and last-good fallback. The CLI guard suite covered refusal of settings writes without the owner flag. No change to the approved layout or to the setup panel's copy-only behavior.
- **Risk:** `an_install_change_survives_another_machines_review_change` reproduced Install reverting to Always, then passed with Install and Review preserved on both machines. Install uses the existing `When` conflict policy and typed settings edit, without a new wire encoding. Local bare repositories only; no hosted repository or live account tested. No open review findings.

## Try it

This is a native window, with no browser unit, walkthrough JSON, or video. Run `python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only here-only-1600` and run the native-window command it prints. In Projects, use the gear for `music-app` and click **Set up the repository**. Expect two commands with Copy buttons. Escape returns to settings without writing them. The fixture is isolated from your settings.

### Owner step

Create an empty **private** Git repository. On each machine, from a shared project's checkout, use the same SSH URL and a different label:

```sh
docket settings connect '<ssh url>' '<label>' --owner
docket settings sync --owner
```

The settings screen should say Synced or show the settings to decide. The app does not create the hosted repository or run the setup commands for you.

## Final gate

**Blocked on an inherited dependency advisory; no passing gate receipt.** `t99t` exited 1 at `c343238be09185c380baf4baf14f1ae24fa88cf4`. Formatting, Clippy, no-desktop, and all workspace tests passed. `cargo deny` then failed on [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724) for locked transitive `zbus` 5.19.0 and 6.6.0. `Cargo.lock` and `deny.toml` match both merge parents. Cargo-deny reports 6.9.0 or newer as the fix and lists four dependents constrained to 5.x. The gate stopped at `deny`; the later checks did not run. See [gate-fail-3.log](gate-fail-3.log). No advisory was suppressed.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Main-checkout `docket check` was valid with no errors. The worktree is clean. Scratch capture sessions exited and no scratch window remains. Next: resolve the dependency advisory separately and rerun the recorded gate on the resulting tip.
