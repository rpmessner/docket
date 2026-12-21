# Get docket on a new machine

docket-tzs · **Not install instructions.** The owner accepted all eight decisions in docket-q-3569b000cf910f25, including automatic updates (04cdffbb65f8). The owner also accepted all four paired-update decisions in docket-q-a1219f68ee32ddfe (f960114c3a07). This records the decisions, not permission to install or enroll a machine.

## Goal

Starting with the README and no prior chat, get from a fresh Mac or Linux desktop to a working docket CLI and window, connect to the desktop through Herdr and start a coordinator on the machine that owns the project.

## Why

The README starts with Cargo and adding a checkout. Neither tells a new Mac user how to get Docket.app. The dotfiles task installs only the binary. The Mac installer builds once, copies the CLI into a managed, ad-hoc signed app and checks their version strings. It cannot tell whether the launcher in a separate skills checkout understands the window. In docket-fk5, an older launcher rejected `--pair` and the owner saw a usage line.

## Decisions

| Question | Options | Owner decision and trade-off |
| --- | --- | --- |
| 1. Build source | Local checkout or signed CI releases | Build the desktop's published integration revision locally with the lockfile. Costs toolchain setup, but the [Mac job](../../.github/workflows/macos.yml) checks builds, not release signing, notarization or distribution. Main can lag the installed desktop. |
| 2. Front door | Dotfiles task, installed subcommand or checkout script | One script in docket. Works before docket, Task or dotfiles exists. Keep the task as a wrapper, not a second installer. |
| 3. Contents | Bundle the toolchain and skills, require everything everywhere, or check by role | Supply docket and its OS launcher. Check external dependencies where used. A viewer needs no local agent stack. |
| 4. Pairing | Require both directions at setup or add each direction separately | Connect viewer to home first. Add the reverse only with separate permission for return messages. Avoid opening inbound SSH on a viewer just to read the board. |
| 5. Updates | Desktop push on merge, pull a verified install receipt or download releases | Each enrolled machine polls for the last successful desktop install, builds that exact revision in the background and shows a running window an update indicator. No inbound SSH required on viewers. |
| 6. Work enrollment | Per-update permission or one-time local enrollment | The owner enrolls work_mac once. Activation is automatic once required fork ports have owner approval and are merged. No desktop agent writes. |
| 7. Relaunch and visibility | Manual restart, automatic relaunch, or an indicator with one-click relaunch | A running window relaunches only when the owner clicks its update indicator, like Chrome and Firefox (owner, 2026-12-17). Preserve windows and drafts, report failures to the desktop and show both versions on the far tab. |
| 8. Removal and permissions | Purge all data, manual deletion or remove verified install outputs | Remove only unchanged files the installer owns. Unlink separately. Ask first on personal machines. The owner drives work_mac. |

### 1–2. One route from the README

Put **Install or update this machine** before checkout setup. Give copyable steps for both platforms, including obtaining Git, the public source URL, how to find the target SHA, prerequisites, the command, expected paths, pairing, repair and removal. No directions that require a working docket session on the new machine.

1. On the desktop, read the installed revision from the proposed setup status output. For the first rollout, the docket coordinator publishes the verified installed integration SHA alongside the setup instructions until status is available. For a first standalone home, use the published integration head identified by the open integration PR into main. Verify the full commit belongs to the published integration history. Stop if unavailable, never substitute a moving branch mid-install.
2. Fetch that revision into a clean, build-only checkout. Show how to use a separate checkout rather than switch branches under ongoing work. Run the proposed `./scripts/bootstrap` there. Default to viewer setup. `--home` also checks coordinator readiness. Neither mode creates a project. `--check` reports the selected role, actual resolved tools, build IDs, gaps and fixes without installing. `--remove` is described below.
3. Preflight the full role-specific set described under Updates before replacing files. Build the default window-enabled CLI once with locked dependencies. On macOS reuse [the paired installer](../../scripts/mac/install.py) for `~/.cargo/bin/docket` and `~/Applications/Docket.app`. On Linux install to the same explicit Cargo root and generate the menu entry with `docket ui install-launcher`. Do not trust a version manager's default install root. Reject dirty build inputs or a changed revision during setup.
4. Open a fresh shell and the OS launcher. Check `docket --version`, setup status and the running window against the same build. Report shadowing on PATH with the expected and actual paths. A missing external prerequisite names the affected step and how to resume. Never report a paired machine just because installation finished.
5. Keep **Set up this checkout** and **Set up this machine** for development and owner-directed local repo listing only. Do not set hooks, run adoption or add the source checkout to the picker. Keep standalone CLI-only installs separate from the managed pair.

Dotfiles retains `task docket:install`, mise, the quoted `DOCKET_DIR` override and missing-checkout skip with a clear message ([M17](macos.md)). Delegate to the same route. The task must not silently install the default checkout's stale main. A direct invocation with no source must fail. `claude:hooks` merges settings and is never part of setup.

### 3. What runs where

Roles describe work, not hardware. A machine can view another home and host unrelated projects.

| Need | Viewer | Project home |
| --- | --- | --- |
| Local build | Git, stable Rust/Cargo, Python 3 and platform build tools | Same for a local window install |
| Platform | Mac: selected Xcode, SDK, Metal compiler and metallib, codesign. Linux: compiler/linker, GPUI development libraries and a working graphics session. README must list tested package commands and supported versions for each target. | Same on the corresponding OS |
| Far connection | SSH client, Herdr Core and `hc`; Herdr app for terminal focus | SSH server, Herdr Core, `hc`, Git and docket available to non-interactive commands. No GUI needed for headless Start. |
| Pull requests | No local `gh` for desktop work | Authenticated `gh` for GitHub reads/actions on the home. Report missing access separately from ticket health. |
| Start | No local launcher for far Start | Python, skills checkout and linked dispatch launcher, orient, dispatch instructions and helpers, owner chat and global instructions, selected signed-in Claude Code or pi for each role. Herdr app for local focus. |

Check the launcher actually selected for that project: repo override, then configured default, then local PATH or the [far dispatch default](../../README.md#coordinators-on-another-machine). Check that the instructions it references resolve, not just that a script is executable. The skills coordinator supplies the install/link and update instructions for approved revisions, including fork paths. Never copy a loose script. The README must give the steps to obtain missing tools, not assume private dotfiles. No automatic third-party package installs, logins, settings merges or Herdr restarts. Local offline ticket work still works without Herdr or GitHub.

### 4. Connect without moving the work

**Owner rule:** [one home per repo](mac-routine.md). The desktop owns upstream docket, skills and dotfiles. A build checkout, check session or temporary adoption helper is not a second coordinator. Questions, approvals, steps, holds and Go marks stay with the home clone.

1. The owner confirms the machines, direction and LAN reachability. The receiving owner checks SSH policy and firewall: LAN only, key only. Exchange just the initiating account's public key, confirm fingerprints through a trusted channel and test SSH before adding a machine. Never distribute private keys or weaken host checking. Stop for owner action on privileges or policy changes.
2. On the viewer use **+ → Add** with a unique alias and the tested SSH destination. Reuse a verified existing entry, never retarget a collision. For authentication use `hc machine login NAME` in a terminal. Check `hc machine ls`, then check the far CLI and launcher through Herdr's actual execution environment. A login-shell success alone is insufficient.
3. Select the connected desktop and its project. Read the desktop board. Far Start uses the desktop's headless launcher and verifies the returned live role and checkout. Focus uses the viewer's Herdr app. No local replacement on failure.
4. For two-way `hc send`, repeat trust, key and machine setup in reverse with separate consent. Verify a harmless addressed exchange in both directions. Until then use the owner to relay replies. A missing reverse route does not break forward viewing.

**Permission boundary (settled).** On my_mac ask before setup, keys, config, update enrollment or removal. Only enrolled updates run without a fresh prompt. The local adoption helper handles only agreed steps. On work_mac the owner runs the steps. No desktop agent writes there. Preserve local forks, work-specific changes, foreman and tmux. Fork updates go through owner-reviewed fork PRs. Keep work identifiers, paths, screenshots and records off public tickets and commits. Follow docket-e7x's final decision, not its earlier migration plan.

### 5–7. Follow desktop installs automatically

**Owner requirement:** after a merge installs on the desktop, every other machine running the docket window, including my_mac and work_mac, should run the same revision without an owner step. This replaces the earlier manual-update proposal. Same version means the same full docket source SHA, not identical Mac and Linux binaries. Local CLI and app still come from one build. The matching skills and dotfiles components travel with that build.

#### Paired updates: four owner decisions

1. **Declare what belongs together.** Each docket revision declares the tested skills and dotfiles commit IDs, components and required capabilities for each role. Read that declaration from the verified docket revision on first install, update and rollback. For a coordinating home include `coordinator-start`, its helpers, the prompts it names and the skills those sessions read. A viewer does not install a local coordinator stack for far Start. Check the actual launcher, prompt paths and skill lookup: a staged script that still reads different live rules fails preflight.
2. **Exclude unrelated changes.** On my_mac and work_mac select only declared components from trusted sources. An independent upstream merge never triggers rollout. Stage the whole required set in isolation. Do not pull a full checkout into live use or repoint shared skill links. Keep using the last verified set until all checks pass.
3. **Respect the work forks.** Keep the [selected port and review process](mac-routine.md). For each required change the local updater checks for an equivalent in an owner-reviewed, merged fork revision and verifies its behavior locally. An upstream SHA or an open PR is not enough. If absent, retain the whole old set and report “Waiting for fork” locally and to the desktop. Recheck automatically. Once ready, switch under the owner's one-time enrollment without another install prompt. Never write to the forks or export private fork identities.
4. **Limit dotfiles to docket tasks and prerequisite checks.** Never edit hooks, relink shell or config files, or run a general dotfiles sync. Where live guards consume docket JSON, check their exact contract against the candidate before switching. If incompatible, retain the old set and report “Waiting for hook update” until a separate reviewed change makes the live guard compatible. Never bypass it.

**Enroll once, locally.** During setup explain the source, automatic execution of new code, relaunch, reporting and revocation. Include an enrollment step for existing installs. Ask first on my_mac. Only the owner on work_mac may enable its local updater, subject to work policy. The standing grant covers fetching and building trusted docket revisions, activating their declared managed components, relaunching docket and returning minimal status. It grants no desktop agent write access, package installation, fork edits, changes to shared skills or additional SSH trust. If standing permission is refused or not allowed, show “Automatic updates not enabled” and count the rollout as incomplete. Do not infer permission from pairing or a previous install. Revocation stops pending work before activation. Removal cancels enrollment and its local schedule first.

#### Trigger and rollout

1. **Publish after success, not on merge.** The desktop coordinator verifies the merged integration revision, verifies and activates the complete desktop set, silently relaunches the desktop window and checks its running revision through `docket ui state`. Only then atomically publish a durable last-good receipt with a monotonically increasing generation and full SHA. A merge alone, failed install or failed relaunch leaves the previous target in force. Keep the receipt available through the desktop CLI even when its window closes.
2. **Pull from each viewer.** A user-level local updater checks at login, wake, reconnect and every five minutes while online over the existing viewer-to-desktop Herdr route. It needs no reverse entry or running window. Pin the enrolled desktop identity and official source locally. Accept only a newer generation from that home and verify the SHA against published integration history. Reject malformed, conflicting or replayed targets. Never take commands, URLs or paths from the receipt. A deliberate desktop rollback needs a new verified generation. Keep receipt and status messages versioned and readable across supported upgrades, independent of the far board protocol. An unknown format stops activation and reports an incompatible updater.
3. **Build locally.** Use an isolated, unlisted source checkout and the same locked installer, not the owner's working tree. Stage and verify every required component before touching the running set. Select the managed CLI, window, skills and tasks as one generation so no launch can see a partial switch. If the effective paths cannot be switched safely, hold the update. Serialize with manual installs and removal. Recheck authorization and the latest target before activation. Skip duplicate work and superseded builds. If offline, keep the last working version and catch up to the latest successful install on reconnect.
4. **Relaunch on the owner's click.** A running window never relaunches by itself (owner, 2026-12-17, docket-iim). Once the candidate is verified it shows a small, browser-style update indicator; the design is chosen from pictures on docket-iim. A failed build shows its failure there and offers nothing that relaunches into it. On the click, activate the candidate, preserve the window's machine, project, drafts and workspace, close only that managed instance and reopen it. If a write is in flight or state cannot be preserved, keep the indicator and say why instead of relaunching. Never kill a session or replay an action. Recheck the effective component identities and capabilities, running revision and CLI before acknowledging success. If the window was deliberately closed, update on disk without opening it and verify the next launch. On activation or relaunch failure restore the entire previous generation and reopen the prior window if it was running. Report rollback failure separately.

| Current state + event | Next state and effect |
| --- | --- |
| Not enrolled + local consent | Checking: read the latest receipt. |
| Checking + target and effective components still verified | Current: acknowledge without reinstalling or relaunching. |
| Checking + component drift | Building: revalidate the whole set before repair. |
| Checking or building + required fork or guard not ready | Waiting: keep the previous generation and report the specific blocker. |
| Waiting + next poll | Checking: recheck prerequisites against the latest target. |
| Checking + newer target | Building: stage one candidate while the old version runs. |
| Building + verified, still current, window closed | Activating: swap on disk and check identity. |
| Building + verified, still current, window open | Ready: keep the candidate staged and show the update indicator. |
| Ready + owner clicks the indicator | Activating: swap, relaunch that window and check identity. |
| Ready + newer target | Building: replace the staged candidate; the indicator stays until the new one is verified. |
| Ready + window closed | Activating: swap on disk and check identity. |
| Building + newer target or busy window | Checking: discard superseded work or retry when safe. |
| Activating + verified | Current: record the generation and report success. |
| Check, build or activation fails | Retry: retain or restore the last complete generation, report the stage and retry with bounded backoff. |
| Current or retry + next poll or reconnect | Checking: converge on the latest receipt, not every missed merge. |
| Any + revoke | Not enrolled: cancel future checks and finish any swap safely. |

**Report back without a reverse connection.** Send status over the same authenticated outbound route to a private desktop update registry, separate from tickets and approvals. Use only an enrolled alias, generation, target and actual docket revisions, timestamp, running/closed state and a bounded stage/error code. Keep logs, host details, paths and work data local. Persist unsent failures locally and retry on reconnect, even after recovery. Deduplicate by enrollment and attempt, and never let a delayed failure replace newer success. The desktop lists each enrolled machine's last check-in and result, for example “Update failed: build. Still on OLD. Retrying.” Mark missed check-ins stale, not successful. A failed viewer never blocks another viewer or the desktop merge.

**Far tab:** compare the actual running revisions on both machines, not the desired receipt or package number. While different show “Here SHORT · NAME SHORT · Updating” with distinct short SHAs and full revisions in details. Replace the last phrase with “Ready to relaunch” (staged and verified, waiting for the click there), “Retrying: STAGE”, “Waiting for reconnect”, “Waiting for fork”, “Waiting for hook update” or “Automatic updates not enabled” as appropriate. If the peer window is closed, label its installed CLI revision instead of claiming it runs. If unreachable, label last-known data and time or show “Version unknown”. Clear the difference only after fresh agreement. Keep compatible actions available during rollout.

Compare the running window's embedded full source revision and build identity with the installed CLI and managed launch target. Package version alone cannot distinguish two builds. Check the actual far endpoint's supported request and feature versions, not equality of desktop and laptop SHAs. Preserve existing per-action checks. A newer optional field cannot grant permission. Skills should expose a non-launching capability check for local pair, focus, fresh, resume and headless JSON, including the referenced skills' readiness. Preserve legacy launch behavior when that probe is absent. Never invoke Start as a setup probe.

#### Window state by operation

At open, refresh, machine or project change and immediately before use, recheck relevant components. From any state the latest check for the current target wins. Discard stale responses. Missing takes precedence over skew for the same operation. Recheck after repair. Copy below is proposed, not design approval.

| Check result → state | What the window says | What still works |
| --- | --- | --- |
| Required components present and compatible → match | No warning. | Normal actions subject to existing permissions. |
| Running or installed local builds differ → skewed | During automatic repair: “Docket is updating.” Outside managed rollout: “Docket changed. Reopen the window. If versions still differ, rerun setup.” | Keep reading. Block actions that depend on the mismatched binary. |
| Launcher lacks only `--pair` → skewed | “Chat not started: update coordinator-start for paired sessions.” | Preserve docket-fk5: on that specific rejection retry once without pair, verify the coordinator and offer Focus. Clear after paired success. |
| Required launcher mode unsupported → skewed | “Update coordinator-start on NAME to use this action.” | Keep other actions. No silent replacement for resume or headless launch. Show the diagnostic, not argparse usage. |
| Far operation incompatible → skewed | “Update docket on NAME to use this action.” Identify the side needing the update when known. | Allow compatible reads. Never send an unsupported mutation or replay it after repair. |
| Required component absent → missing | “COMPONENT not found on NAME. Check setup.” For a missing launcher point to skills setup. | Disable only dependent actions. A viewer without local skills is healthy. If no window can start, setup prints the diagnosis. |
| Connection or check failed → unknown | “Could not check NAME. Check the Herdr connection and retry.” | Preserve local work. Do not infer missing software or act on stale far data. |

### 8. Install ownership and removal

Serialize install, update and removal per user. Keep a private local receipt of managed destinations, content identities and resolved component revisions for the active generation, never credentials or project records. Stage and verify before success. On failure restore the previous complete set and receipt. After interruption detect partial work and recover before another change. Refuse redirected destinations, unmanaged collisions and edited files. For an existing pre-receipt install, show the conflict and require owner review and backup before replacement. Never infer ownership from a filename.

Quit docket, preview the list and confirm `--remove` from a trusted checkout. Remove only matching installer-owned outputs: CLI, app or Linux menu entry, private staged components and install metadata. Leave modified items listed for review. A repeat is harmless. Preserve checkouts, config, local stores, hooks, skills, tools and Herdr sessions. Separately, the owner can remove each confirmed Herdr entry and revoke only its dedicated public-key grant on the receiving side after checking for other users. Never tear down shared SSH access as part of uninstall.

## Non-goals and ask-first boundaries

No implementation, public releases, repo adoption, record sync, automatic trust changes or migration of work projects. Actual personal pairing and work checkout cleanup remain docket-jm4 and docket-hp6. Route far-view parity bugs to docket-21m. Ask again before changing these boundaries, introducing signing infrastructure or replacing owner-managed files. Review visible changes separately before building them.

## Acceptance checks and verification plan

1. **Owner's my_mac dry run after approval and implementation.** Give a fresh agent only the README and owner consent for named steps. No chat hints or script archaeology. Starting without docket, install, open from the Dock, verify the shell CLI, link and select the desktop. Compare Board counts, Questions, Your steps and Pull requests at the same instant. No local docket project. Record every undocumented step as a failure. The owner handles credentials and interactive checks.
2. Repeat from a clean supported Linux account via the menu. In a disposable home project verify local paired Start, far headless Start and Focus against live Herdr labels. Answer and Undo a disposable question remotely, observing the home change and no viewer record. Never use real approvals. Test forward-only and two-way routes separately.
3. In isolated installer tests on both OSes exercise missing tools, missing checkout, paths with spaces, dirty or moving source, PATH shadowing, unmanaged files, second install, concurrent install, interrupted replacement and failed signing. Compare prior binaries, launch targets, receipt, config and records before and after failure. CLI-only reading must remain possible.
4. At the window's existing launcher and far-response test seams cover every row above, including equal package versions with different builds, stale responses, an older launcher without the probe, `--pair` rejection versus unrelated exit 2, and recovery. Assert invocation counts and absence of forbidden writes. Check the installed OS launcher as well as terminal launch.
5. Remove twice in isolation, including an edited launcher and unrelated SSH entry. Compare retained data and access. Only verified managed outputs disappear. Review the work-machine instructions without making changes there.
6. In isolated desktop and viewer fixtures, merge without installing, then fail desktop relaunch: neither advances the target. Complete an install. Within one poll interval online viewers begin updating without a prompt. Verify an update indicator in each open window and no relaunch until it is clicked; after the click, identical source SHAs, retained draft and selection; a closed window updates on disk without opening. Check both ends of the far tab during skew and after convergence.
7. Exercise offline catch-up across two installs, revoked consent, a stale target, failed build, failed relaunch and delayed status delivery. Confirm rollback, sanitized failure and recovery on the desktop, no duplicate activation and no changes on an unenrolled work fixture. Final rollout requires both Macs enrolled under approved rules and a successful automatic update observed on each.
8. Reproduce docket-fk5 in isolation: stage a new window with an old launcher, then a new launcher reading stale prompts. Neither set activates. Verify an unrelated merge has no effect, an unmerged fork port or incompatible guard holds the entire update with the right status, and a reviewed compatible set activates on the next check. Fail the switch midway and verify every prior component still resolves together. Compare live hooks, shell/config links and unrelated skills before and after.

## Follow-up ownership

After approval, docket owns the README, role declarations, whole-set installer and rollback, build identity, desktop receipt, local updater, relaunch, status reporting and compatibility checks. Dotfiles owns isolated docket task delegation, guard compatibility checks and platform prerequisites, including how to run the per-user schedule on each OS. Skills owns isolated launcher, prompt and skill resolution, readiness and capability reporting. Each coordinator verifies their own change before the joint README trial. Leave receipt encoding, probe transport, package lists validated on each OS and window layout to those builds. No change to the current install route until its replacement passes the trial.
