# Footer scope (docket-xg4.29)

The footer names the all-projects running count and limit, shows the repo share separately, and names both Start actions. **Global coordinator · Live** puts the address in the hover tip. **N stalled** opens the counted repo's List with only Stalled selected. Limit choices and coordinator actions are unchanged. `docs/specs/footer-scope.md` matches the approved spec byte for byte.

Final HEAD: `44e508bc0e05e0206512c3d81be49e348037cfb5`. Commits: `3ab59382`, `f619f35f`, `2e4f9526`, `44e508bc`. The fetch returned `Permission denied (publickey)`, so I merged the coordinator's exact cached main pin, `9b282791b7023b552c8f97e1cf6f16126d608207`. The checkout is clean.

## The Stalled count and List can disagree

The chip still counts `Shell::stalled(repo)`, the Work approvals problems in the base build. List still filters by `graph::display_state`. An approved open ticket that no one has claimed can count in the chip but appear as Ready in List. An active build whose gate has stalled can count in the chip but appear as Building in List. The coordinator directed this build to leave both predicates unchanged. `docket-xg4.44` settles which tickets Stalled should count; #479 was not merged.

The native fixture has two approved, claimed tickets whose agents ended (`docket-map.1` and `.2`), two active tickets in `docket`, and five active builds outside it. The other tickets are unapproved. There are no stalled gates or unclaimed approvals in the main capture scenes, so the two ended claims are in both sets. The separate help scene approves one open ticket with the global limit unset.

## Native evidence

[Manifest](evidence/manifest.json) contains nine before-and-after pairs and the extra help-text pair. Private headless Sway rendered 1198 × 684 dark and 658 × 684 light. The capture script checked the window PID, dimensions, and embedded source SHA. Before uses `9b282791`; after uses `44e508bc`. The List crop omits the right pane. The List itself already existed; the shortcut to its Stalled filter is new.

Visual change: docket-xg4.29/all-projects-1198-dark
Visual change: docket-xg4.29/all-projects-658-light
Visual change: docket-xg4.29/epic-1198-dark
Visual change: docket-xg4.29/epic-658-light
Visual change: docket-xg4.29/global-tip-1198-dark
Visual change: docket-xg4.29/limit-tip-658-light
Visual change: docket-xg4.29/list-stalled-1198-dark
Visual change: docket-xg4.29/repo-1198-dark
Visual change: docket-xg4.29/repo-658-light

## Differences from the approved pictures

The captures are cropped native windows, not full-window mockups. Tooltip positions follow the native pointer. At 658, the coordinator-approved spacing fix keeps **No global coordinator** and **Harbour desk rollout** whole. In the All projects row, horizontal panel padding went from 7 to 4 px per side and gaps from 4 to 3 px. The limit button padding went from 7 to 4 px per side, and the stalled button padding from 5 to 4 px per side. In the epic row, panel padding went from 7 to 6 px per side and panel and coordinator gaps from 4 to 3 px. The actions and counts remain on one row. The render tests also checked that both repo and global stopped and resume-failed buttons fit at 658.

## Changes outside the pictures

In All projects, clicking a repo's stalled button opens that repo's List rather than an all-projects List. Its tip names the destination, for example **Show stalled tickets in docket**. Work approvals now says **Choose Set limit for all projects below to let approved work start.** The extra crops in the manifest show that sentence before and after.

## Review notes

- **Standards.** The first gate caught an overlong renderer, a redundant guard, and fixture writes and arithmetic the lint floor disallows. The follow-up split the limit trigger and repo share into their own functions and fixed the fixture. No protected files or lint allowances changed. Reviewed against `4b438090` and checked the build's own diff against `9b282791` after the merge.
- **Spec.** Native captures caught two clipped labels at 658. The spacing fix and a rendered-text test now check that both paint whole. The List test starts with the old Ready filter, clicks from both repo and All projects, then checks the single-status filter, the two displayed stalled tickets, and the absence of rows from another repo. The count mismatch above is the one known exception, deferred to `docket-xg4.44` by the coordinator.
- **Risk.** Rendered input tests exercise the existing limit menu, keyboard focus, the repo selection path, and the #495 Resume actions. No changes to persistence, wire formats, shared config, or concurrency. Native Linux was checked. Native macOS and assistive technology were not checked.

## Verification

Failing-first window tests showed the missing global, capacity, and epic labels, the stalled click leaving Timeline open, and the compact global text clipping. The focused clippy check passed. The footer, navigation, and Resume run reported `45 passed; 0 failed`. `docket check` returned valid with zero errors and 20 existing warnings. The final native footer, tip, and help montage compares pixel for pixel with the capture before the lint-only follow-up.

Final gate command, run once on passing HEAD `44e508bc0e05e0206512c3d81be49e348037cfb5`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.29 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.29: ok
gates feat/docket-xg4.29-footer-scope: ok
```

`t5mz` exited 0. The earlier lint failure is in `gate-fail-1.log`. No child agents or owner windows were opened. The capture driver closed its Docket and Sway processes. No private capture runtime remains. The host Hyprland window list shows only the existing Docket window under `/run/user/1000`.

Command terminals for retirement: `t5gn`, `t5h3`, `t5h8`, `t5hd`, `t5hf`, `t5hj`, `t5hm`, `t5hp`, `t5hs`, `t5hx`, `t5jt`, `t5jy`, `t5jz`, `t5k7`, `t5k8`, `t5kc`, `t5kd`, `t5kg`, `t5kv`, `t5ky`, `t5m1`, `t5m6`, `t5m7`, `t5m9`, `t5mc`, `t5mg`, `t5mn`, `t5mr`, `t5my`, `t5mz`.

## Try it

From `~/dev/utils/docket-xg4.29-footer-scope`, replay the native afters into an empty folder:

```sh
python3 target/footer-capture.py target/debug/docket after "$(mktemp -d)" 44e508bc0e05e0206512c3d81be49e348037cfb5
```

The driver seeds a disposable Git repo and fake Herdr listings, clicks the stalled button in the List capture, and records PNGs with `grim`. Expect two **Stalled** results for the fixture. The native app has no preview unit, owner, URL, database, browser walkthrough JSON, or video.
