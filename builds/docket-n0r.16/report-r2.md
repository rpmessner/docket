# docket-n0r.16 — Install in project settings

## Summary

Under **After the merge → Install**, choose **Always**, **Only for risky changes**, or **Never**. The row shows the draft choice and marks it **changed** when it differs from the template. **Use this** puts **Always** back in the draft. Preview and Save use the existing settings store. The examples use the checklist under Approve.

If the registered main checkout has no valid committed `.agents/closeout.toml`, the row says **No install command** and the pane explains that nothing installs after a merge. It offers no choices. This change does not run an installer or activate saved rules.

Tickets: docket-n0r.16
Design: docket-n0r.16 docket-q-af973dcd76e04533 86500998f34fe83451531f8c1947283e0a60f76ec4e9b112f896e6a4acdd1970 A: build as drawn
Visual change: docket-n0r.16/install-1600: Install choices, template reset, changed badge and examples
Visual change: docket-n0r.16/preview-1600: Install draft value beside the save preview
Visual change: docket-n0r.16/no-command-1600: Explanation without choices when there is no install command
Visual change: docket-n0r.16/install-800: Install choices at the narrow width, with All steps to go back

## Try it

1. In the candidate Docket window, open **Projects** and click the gear for a project with a committed install command. Select **Install** under **After the merge**. The candidate binary is `/var/tmp/docket-n0r.16-install-setting/docket-after`.
2. Start from **Always**, choose **Only for risky changes**, then click **Preview and save**. Expect `Install: Always → Only for risky changes`.
3. Click **Save**. In that project's checkout, `docket settings show --json | jq -r '.settings[] | select(.setting == "install") | .value'` should print `risky`. For a scratch project, click **Use this**, preview, and save again to restore `always`.
4. Open Install on a project without a declared command. Expect the explanation with no radio buttons, template button, or examples.

This is a native window. There is no browser preview unit, URL, database, or walkthrough recording. The pictures and save check used a made-up `harbour-reports` project in private headless Sway. No scratch window remains.

## Evidence

- **Red:** `cargo test -p docket-window --locked install_choices_preview_save_and_reset_against_the_template` failed on `Always` vs. `Never`. `cargo test -p docket-window --locked view::picker::settings::tests` then caught a draft edit without an install command (`1` vs. `0` unsaved changes).
- **Green:** `cargo test -p docket-window --locked settings` passed 27 tests. Focused Clippy passed with warnings denied. In the running candidate, CLI read-back confirmed `risky` after Save and `always` after **Use this** plus Save. Pressing `2` on the no-command pane left no unsaved changes.
- **Pictures:** `~/dev/utils/docket-worktrees/docket-n0r.16-install-setting/builds/docket-n0r.16/evidence/manifest.json` lists all four pairs. The 1600×795 light crops and 800×745 dark crops include the whole settings header and History. Each of the eight PNGs has zero differing pixels against its approved reference. The before preview stages the same draft via the CLI because the before window cannot edit Install.
- **Tracker:** `docket check` in the main checkout reported no errors and existing claim warnings.

Captured: 71098799036ce4fa26f92d0a0292c3457d3a91bd 133e6a0cd117c5a9d4fb19d8c29a91020e2f5c2e

## Review notes

- **Standards:** Reuses the existing editor machine and `Store`. Focused Clippy caught discarded errors in the declaration reader and writes outside the repo's fixture pattern; fixed without suppressions. No open findings.
- **Spec:** All four approved states match. The narrow pane uses **All steps**, not tabs. The selected radio, template reset, and footer Save retain the familiar settings pattern (Jakob's Law). Hierarchy, alignment, type and density match the approved crops. The saved count in the header and amber example text in the dark theme are inherited as approved. No open findings.
- **Risk:** The only write is the existing versioned settings save. The test reads the saved version and verifies only one setting changed; the native window/CLI check independently reads it back (proof level 5). The declaration is read, not executed. No schema, activation, or close-out policy changed. Live installation was not executed or verified.
- **Optional cleanup not run:** The guard refused the scratch fixture's draft reset with `BLOCKED: Owner action or unclear target: ask the owner through a docket question.` I did not retry it. This did not affect the captures or gate. Exact refused command:

```sh
set -e; scratch=/var/tmp/docket-n0r.16-install-setting; fixture=$scratch/fixtures/after-preview-1600; cd "$fixture/harbour-reports"; env XDG_DATA_HOME="$fixture/data" XDG_CONFIG_HOME="$fixture/config" DOCKET_CONFIG_DIR="$fixture/config/docket" "$scratch/docket-after" settings discard --owner; env XDG_DATA_HOME="$fixture/data" XDG_CONFIG_HOME="$fixture/config" DOCKET_CONFIG_DIR="$fixture/config/docket" "$scratch/docket-after" settings show --json | jq -r '.settings[] | select(.setting=="install") | .value'
```

## Commits and final gate

- `bb7d072b692b3ad46cfa4427a35d0dcb6a29ca59` — Edit Install in project settings.
- `133e6a0cd117c5a9d4fb19d8c29a91020e2f5c2e` — Merge the updated main tip with the zbus advisory fix, without conflicts. Recaptured both revisions at this base and head.

Passing HEAD: `133e6a0cd117c5a9d4fb19d8c29a91020e2f5c2e`. The worktree is clean. The exact recorded command list contains one gate:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.16 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Receipt: `~/dev/utils/docket/builds/docket-n0r.16/gates.json`. Terminal `t9g1` exited 0. Final output:

```text
check_gate docket-n0r.16: ok
gates feat/docket-n0r.16-install-setting: ok
```

Timings: fmt 2s, Clippy 40s, no-desktop 0s, workspace tests 936s, deny 1s, lint floor 0s, text guard 2s, script tests 29s, mac tests 0s; total 2,823s including slot wait. The coordinator asked me to stop the superseded gate `t9br` (exit 143) after main moved. No remaining build work.

Scratch command terminals, all exited: `t994`, `t99f`, `t99r`, `t99w`, `t9b0`, `t9b2`, `t9b4`, `t9b6`, `t9bf`, `t9bm`, `t9br`, `t9ft`, `t9fy`, `t9g1`. No interactive test agents were started.
