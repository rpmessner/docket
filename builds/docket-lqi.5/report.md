# docket-lqi.5 — launch Docket.app from the Dock

Linux gate passed. Clean branch `feat/docket-lqi.5-dock-launch` at `e0886c7299452739fee4f75ae9bf82ba99d4d4c2`. Merging `origin/feat/docket-dnc.37.3-split-desk` returned Already up to date (`75fe1c4`). Native results outstanding. No push, PR, child terminals, Mac access, window launch or capture by this build.

## Changes

- `ab8bfb0` **Linux and macOS:** parse the documented `docket ui --machine NAME` as an option, not a subcommand. Coordinator approved this narrow shared fix separately. The Linux integration test failed with `unknown command 'other'` before the fix and now verifies both the switch-in-window instruction and focus refusal.
- `d21f9aa` Only the no-argument bundle defaults to `ui`. Preserve CLI help and verbs. Reuse the directory claim, discovery and matching State PID. On macOS activate that PID using AppKit via `/usr/bin/osascript` and verify it becomes frontmost; otherwise report already open. `ui install-launcher` points to the script. Dock reopen uses the existing GPUI/AppKit default reopen behavior.
- `e0886c7` `scripts/mac/install.sh` installs `~/Applications/Docket.app` and `~/.cargo/bin/docket` from one locked Cargo install. Explicit `--root` avoids version-manager redirection. The settings are at the top of `scripts/mac/install.py`. It checks the source revision, signs locally, checks versions and prints the commit and both destinations. The separate launch check uses a temporary clone, private XDG folders and window metadata, not screenshots.

## Remaining checks

Coordinator after publishing the branch: `gh workflow run macos.yml --ref feat/docket-lqi.5-dock-launch -f full=true`. This checks Rust on the Mac, not the interactive script.

### Try it — owner only

Quit Docket first. From the clean docket checkout containing this change, type **`scripts/mac/check-launch.sh`**. This installs the real app and CLI, then repeats the install twice. When Graph appears, return to the terminal and press Return at the prompt. Once Docket comes forward, click the yellow minimize button, wait two seconds, then click Docket in the Dock. Report the final line, `RESULT: PASS` or `RESULT: FAIL <code>`.

PASS means the paired install, signature and version checks succeeded; racing CLI and LaunchServices produced one responding, visible foreground window; the installed app opened cold, `--machine` left it alone, normal CLI reuse brought it forward, and minimize/Dock reopen preserved the PID, Local machine, Graph visit and history. A simulated unavailable PID produced the refusal message. Quit and a cold CLI restart produced a new foreground PID. No browser preview or walkthrough applies.

## Review notes

Reviewed against `75fe1c4d00e4e142cb0870549e49fe04338ab02a` in this session.

- **Standards:** Fixed Clippy's untyped discard and forbidden test write. Platform selection and activation stay in `docket-platform`. No new dependency, lint exception or protected configuration change. Formatting, boundary and `git diff --check` passed.
- **Spec:** Fixed the parser issue above. No open code finding. The bundle, focus and retention decisions failed their initial positive assertions and passed after implementation. The installed app's actual behavior, Swift probe, ad-hoc signing and LaunchServices environment still require the owner check. No claims about remote machines, notifications or dotfiles installation.
- **Risk:** Fixed a signing-failure test that left the new CLI beside the old bundle. Installer tests exercise repeat installs, paths with spaces, refusal of linked/unmanaged destinations and restoration of the old executable. Pair replacement is not crash-atomic across directories; rerun the installer after interruption. No wire or persistent ticket changes. Existing claim-race, wrong-PID and ambiguous-peer tests passed. No remaining Critical or Important finding from local review.

## Evidence

`CARGO_BUILD_WARNINGS=deny` Darwin `cargo check` and Clippy passed for `-p docket-cli -p docket-platform --no-default-features --locked --target aarch64-apple-darwin`, including the macOS focus adapter. With default features `gpui_platform_apple` could not include `OUT_DIR/shaders.metallib`: no Apple Metal build on this Linux host. `scripts/mac/check-launch.sh` refused Linux with `RESULT: FAIL macOS`. Main-checkout `docket check` valid, no errors, unrelated ticket warnings.

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exited 0. 977 Rust passes including the repeated boundary test, zero failed or ignored. Two existing fixture diagnostics about missing evidence and recommendation, no compiler warnings. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (985 tests, 0 expectations)
Ran 10 tests in 0.324s
OK
Ran 7 tests in 0.002s
OK
```

The coordinator agreed to skip an optional extra Python socket probe after the guard refused it. No retry. The Rust CLI integration test is the evidence. Refusal: `BLOCKED: The guard could not tell where this script writes. Write the file with the file tool or split the command so the destination is a literal path.` Command:

```sh
PYTHONPATH=scripts/mac python3 -B - <<'PY'
import launch,tempfile
from pathlib import Path
launch.CLI=Path('target/debug/docket').resolve()
with tempfile.TemporaryDirectory() as d:
 root=Path(d)
 (root/'docket').mkdir()
 (root/'docket/config.toml').touch()
 launch.refusal(root,dict(HOME=d,PATH='/usr/bin:/bin',XDG_CONFIG_HOME=d),dict(screen='Graph',size=[100,100],scroll=dict.fromkeys('board drawer repos notices finished'.split(),[0,0])))
 print('actual CLI refusal OK')
PY
rg -A3 'def interrupted' scripts/mac/run.py; git diff 75fe1c4...HEAD -- crates/docket-cli/src/args.rs; git status --short; head -40 scripts/mac/install.py
```
