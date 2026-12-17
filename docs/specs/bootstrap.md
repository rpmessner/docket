# Get docket on a new machine

Draft for owner review · docket-tzs · **Not install instructions.** Only the two owner rules below are settled. The six numbered proposals await approval.

## Goal

Starting with the README and no prior chat, get from a fresh Mac or Linux desktop to a working docket CLI and window, connect to the desktop through Herdr and start a coordinator on the machine that owns the project.

## Why

The README starts with Cargo and adding a checkout. Neither tells a new Mac user how to get Docket.app. The dotfiles task installs only the binary. The Mac installer builds once, copies the CLI into a managed, ad-hoc signed app and checks their version strings. It cannot tell whether the launcher in a separate skills checkout understands the window. In docket-fk5, an older launcher rejected `--pair` and the owner saw a usage line.

## Decisions

| Question | Options | Recommendation and trade-off |
| --- | --- | --- |
| 1. Build source | Local checkout or signed CI releases | Build the desktop's published integration revision locally with the lockfile. Costs toolchain setup, but the [Mac job](../../.github/workflows/macos.yml) checks builds, not release signing, notarization or distribution. Main can lag the installed desktop. |
| 2. Front door | Dotfiles task, installed subcommand or checkout script | One script in docket. Works before docket, Task or dotfiles exists. Keep the task as a wrapper, not a second installer. |
| 3. Contents | Bundle the toolchain and skills, require everything everywhere, or check by role | Supply docket and its OS launcher. Check external dependencies where used. A viewer needs no local agent stack. |
| 4. Pairing | Require both directions at setup or add each direction separately | Connect viewer to home first. Add the reverse only with separate permission for return messages. Avoid opening inbound SSH on a viewer just to read the board. |
| 5. Updates | Background updates, identical commits everywhere or explicit compatible updates | Rerun setup. Require one local docket build and check capabilities across repos and machines. Independent upgrades can leave individual actions unavailable. |
| Owner rule: permission | Unattended or owner-controlled | **Settled:** ask first on personal machines. The owner drives work_mac. No unattended changes. |
| 6. Removal | Purge all data, manual deletion or remove verified install outputs | Remove only unchanged files the installer owns. Leave pairing and records for separate owner decisions. |

### 1–2. One route from the README (proposed)

Put **Install or update this machine** before checkout setup. Give copyable steps for both platforms, including obtaining Git, the public source URL, how to find the target SHA, prerequisites, the command, expected paths, pairing, repair and removal. No directions that require a working docket session on the new machine.

1. On the desktop, read the installed revision from the proposed setup status output. For the first rollout, the docket coordinator publishes the verified installed integration SHA alongside the setup instructions until status is available. For a first standalone home, use the published integration head identified by the open integration PR into main. Verify the full commit belongs to the published integration history. Stop if unavailable, never substitute a moving branch mid-install.
2. Fetch that revision into a clean, build-only checkout. Show how to use a separate checkout rather than switch branches under ongoing work. Run the proposed `./scripts/bootstrap` there. Default to viewer setup. `--home` also checks coordinator readiness. Neither mode creates a project. `--check` reports the selected role, actual resolved tools, build IDs, gaps and fixes without installing. `--remove` is described below.
3. Preflight before replacing files. Build the default window-enabled CLI once with locked dependencies. On macOS reuse [the paired installer](../../scripts/mac/install.py) for `~/.cargo/bin/docket` and `~/Applications/Docket.app`. On Linux install to the same explicit Cargo root and generate the menu entry with `docket ui install-launcher`. Do not trust a version manager's default install root. Reject dirty build inputs or a changed revision during setup.
4. Open a fresh shell and the OS launcher. Check `docket --version`, setup status and the running window against the same build. Report shadowing on PATH with the expected and actual paths. A missing external prerequisite names the affected step and how to resume. Never report a paired machine just because installation finished.
5. Keep **Set up this checkout** and **Set up this machine** for development and owner-directed local repo listing only. Do not set hooks, run adoption or add the source checkout to the picker. Keep standalone CLI-only installs separate from the managed pair.

Dotfiles retains `task docket:install`, mise, the quoted `DOCKET_DIR` override and missing-checkout skip with a clear message ([M17](macos.md)). Delegate to the same route. The task must not silently install the default checkout's stale main. A direct invocation with no source must fail. `claude:hooks` merges settings and is never part of setup.

### 3. What runs where (proposed)

Roles describe work, not hardware. A machine can view another home and host unrelated projects.

| Need | Viewer | Project home |
| --- | --- | --- |
| Local build | Git, stable Rust/Cargo, Python 3 and platform build tools | Same for a local window install |
| Platform | Mac: selected Xcode, SDK, Metal compiler and metallib, codesign. Linux: compiler/linker, GPUI development libraries and a working graphics session. README must list tested package commands and supported versions for each target. | Same on the corresponding OS |
| Far connection | SSH client, Herdr Core and `hc`; Herdr app for terminal focus | SSH server, Herdr Core, `hc`, Git and docket available to non-interactive commands. No GUI needed for headless Start. |
| Pull requests | No local `gh` for desktop work | Authenticated `gh` for GitHub reads/actions on the home. Report missing access separately from ticket health. |
| Start | No local launcher for far Start | Python, skills checkout and linked dispatch launcher, orient, dispatch instructions and helpers, owner chat and global instructions, selected signed-in Claude Code or pi for each role. Herdr app for local focus. |

Check the launcher actually selected for that project: repo override, then configured default, then local PATH or the [far dispatch default](../../README.md#coordinators-on-another-machine). Check that the instructions it references resolve, not just that a script is executable. The skills coordinator supplies the install/link and update instructions for approved revisions, including fork paths. Never copy a loose script. The README must give the steps to obtain missing tools, not assume private dotfiles. No automatic package installs, logins, settings merges or service restarts. Local offline ticket work still works without Herdr or GitHub.

### 4. Connect without moving the work (proposed)

**Owner rule:** [one home per repo](mac-routine.md). The desktop owns upstream docket, skills and dotfiles. A build checkout, check session or temporary adoption helper is not a second coordinator. Questions, approvals, steps, holds and Go marks stay with the home clone.

1. The owner confirms the machines, direction and LAN reachability. The receiving owner checks SSH policy and firewall: LAN only, key only. Exchange just the initiating account's public key, confirm fingerprints through a trusted channel and test SSH before adding a machine. Never distribute private keys or weaken host checking. Stop for owner action on privileges or policy changes.
2. On the viewer use **+ → Add** with a unique alias and the tested SSH destination. Reuse a verified existing entry, never retarget a collision. For authentication use `hc machine login NAME` in a terminal. Check `hc machine ls`, then check the far CLI and launcher through Herdr's actual execution environment. A login-shell success alone is insufficient.
3. Select the connected desktop and its project. Read the desktop board. Far Start uses the desktop's headless launcher and verifies the returned live role and checkout. Focus uses the viewer's Herdr app. No local replacement on failure.
4. For two-way `hc send`, repeat trust, key and machine setup in reverse with separate consent. Verify a harmless addressed exchange in both directions. Until then use the owner to relay replies. A missing reverse route does not break forward viewing.

**Permission boundary (settled).** On my_mac ask before any change, including setup, keys, config, updates or removal. The local adoption helper handles only agreed steps. On work_mac the owner runs the steps. No desktop agent writes there. Preserve local forks, work-specific changes, foreman and tmux. Fork updates go through owner-reviewed fork PRs. Keep work identifiers, paths, screenshots and records off public tickets and commits. Follow docket-e7x's final decision, not its earlier migration plan.

### 5. Update and recover (proposed)

The desktop coordinator records the published SHA after each install. Use the same installer for coordinator installs and owner updates. Fetch, inspect the target, rerun and reopen the window. Do not restart Herdr or interrupt sessions. Update skills through its own approved route when a capability is missing. No background pulls. Different repos do not share a version number.

Compare the running window's embedded full source revision and build identity with the installed CLI and managed launch target. Package version alone cannot distinguish two builds. Check the actual far endpoint's supported request and feature versions, not equality of desktop and laptop SHAs. Preserve existing per-action checks. A newer optional field cannot grant permission. Skills should expose a non-launching capability check for local pair, focus, fresh, resume and headless JSON, including the referenced skills' readiness. Preserve legacy launch behavior when that probe is absent. Never invoke Start as a setup probe.

#### Window state by operation

At open, refresh, machine or project change and immediately before use, recheck relevant components. From any state the latest check for the current target wins. Discard stale responses. Missing takes precedence over skew for the same operation. Recheck after repair. Copy below is proposed, not design approval.

| Check result → state | What the window says | What still works |
| --- | --- | --- |
| Required components present and compatible → match | No warning. | Normal actions subject to existing permissions. |
| Running or installed local builds differ → skewed | “Docket changed. Reopen the window. If versions still differ, rerun setup.” | Keep reading. Block actions that depend on the mismatched binary. |
| Launcher lacks only `--pair` → skewed | “Chat not started: update coordinator-start for paired sessions.” | Preserve docket-fk5: on that specific rejection retry once without pair, verify the coordinator and offer Focus. Clear after paired success. |
| Required launcher mode unsupported → skewed | “Update coordinator-start on NAME to use this action.” | Keep other actions. No silent replacement for resume or headless launch. Show the diagnostic, not argparse usage. |
| Far operation incompatible → skewed | “Update docket on NAME to use this action.” Identify the side needing the update when known. | Allow compatible reads. Never send an unsupported mutation or replay it after repair. |
| Required component absent → missing | “COMPONENT not found on NAME. Check setup.” For a missing launcher point to skills setup. | Disable only dependent actions. A viewer without local skills is healthy. If no window can start, setup prints the diagnosis. |
| Connection or check failed → unknown | “Could not check NAME. Check the Herdr connection and retry.” | Preserve local work. Do not infer missing software or act on stale far data. |

### 6. Install ownership and removal (proposed)

Serialize install, update and removal per user. Keep a private local receipt of managed destinations, content identities and installed revision, never credentials or project records. Stage and verify before success. On failure restore the previous pair and receipt. After interruption detect partial work and recover before another change. Refuse redirected destinations, unmanaged collisions and edited files. For an existing pre-receipt install, show the conflict and require owner review and backup before replacement. Never infer ownership from a filename.

Quit docket, preview the list and confirm `--remove` from a trusted checkout. Remove only matching managed CLI, app or Linux menu entry and associated install metadata. Leave modified items listed for review. A repeat is harmless. Preserve checkouts, config, local stores, hooks, skills, tools and Herdr sessions. Separately, the owner can remove each confirmed Herdr entry and revoke only its dedicated public-key grant on the receiving side after checking for other users. Never tear down shared SSH access as part of uninstall.

## Non-goals and ask-first boundaries

No implementation, public releases, repo adoption, record sync, automatic trust changes or migration of work projects. Actual personal pairing and work checkout cleanup remain docket-jm4 and docket-hp6. Route far-view parity bugs to docket-21m. Ask again before changing these boundaries, introducing signing infrastructure or replacing owner-managed files. Review visible changes separately before building them.

## Acceptance checks and verification plan

1. **Owner's my_mac dry run after approval and implementation.** Give a fresh agent only the README and owner consent for named steps. No chat hints or script archaeology. Starting without docket, install, open from the Dock, verify the shell CLI, link and select the desktop. Compare Board counts, Questions, Your steps and Pull requests at the same instant. No local docket project. Record every undocumented step as a failure. The owner handles credentials and interactive checks.
2. Repeat from a clean supported Linux account via the menu. In a disposable home project verify local paired Start, far headless Start and Focus against live Herdr labels. Answer and Undo a disposable question remotely, observing the home change and no viewer record. Never use real approvals. Test forward-only and two-way routes separately.
3. In isolated installer tests on both OSes exercise missing tools, missing checkout, paths with spaces, dirty or moving source, PATH shadowing, unmanaged files, second install, concurrent install, interrupted replacement and failed signing. Compare prior binaries, launch targets, receipt, config and records before and after failure. CLI-only reading must remain possible.
4. At the window's existing launcher and far-response test seams cover every row above, including equal package versions with different builds, stale responses, an older launcher without the probe, `--pair` rejection versus unrelated exit 2, and recovery. Assert invocation counts and absence of forbidden writes. Check the installed OS launcher as well as terminal launch.
5. Remove twice in isolation, including an edited launcher and unrelated SSH entry. Compare retained data and access. Only verified managed outputs disappear. Review the work-machine instructions without making changes there.

## Follow-up ownership

After approval, docket owns the README, installer, build identity, diagnostics and compatibility checks. Dotfiles owns task delegation and platform prerequisites. Skills owns launcher readiness, capability reporting and link instructions. Each coordinator verifies their own change before the joint README trial. Leave receipt encoding, probe transport, package lists validated on each OS and window layout to those builds. No change to the current install route until its replacement passes the trial.
