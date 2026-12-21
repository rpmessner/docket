## Summary

Tickets: docket-c9s.2
Design: docket-c9s.2 docket-q-e019dddfbcc852bd aada37d2a44460ae83c244dcee1b70e9d2ad30fe577fc95dbd3b6a725a39da7a Popover

The repo and global footers show a stopped coordinator when Herdr reports one labelled, idle shell for that role. Open the footer popover to Resume. The window uses the existing `coordinator-start` path, disables the action while Herdr confirms the launch, and offers Retry if the same shell remains. Start, Focus, and conflict controls keep their existing behavior.

Visual change: docket-c9s.2/bare-shell-1198-dark: The dark footer opens the stopped explanation and Resume at 1198 px.
Visual change: docket-c9s.2/bare-shell-658-light: The light footer opens the same popover at 658 px.
Visual change: docket-c9s.2/resume-running: The open popover explains the Herdr check and disables Resuming.
Visual change: docket-c9s.2/resume-failed: The popover shows the approved confirmation failure and Retry.
Visual change: docket-c9s.2/global-bare-shell: The All projects footer offers the same recovery for the global coordinator.
Visual change: docket-c9s.2/context: The closed popover leaves only the stopped control in the footer.

Commit: `2279da8dd856598f9627820682fe664cef33c00e` on `feat/docket-c9s.2-resume-popover`.

## Evidence

Captured: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa 2279da8dd856598f9627820682fe664cef33c00e

`evidence/manifest.json` lists all six before/after PNG pairs. The captures use private headless Sway, fake Herdr listings, and a fake launcher. Base showed an agent-selection message for the repo shell and an unreachable-coordinator conflict for the global shell. The final failure capture let the real window wait for Herdr confirmation to expire while the fake listing still showed the shell.

The first focused repo input test failed on the base as expected: `missing Coordinator: stopped`. The final `cargo test --locked -p docket-window input_tests::wake::resume -- --test-threads=3` passed all 13 tests. They cover both roles with a stopped shell, one live coordinator, a conflict, and no terminal. Input checks cover Resume, the disabled in-flight action, error details, Retry, successful confirmation, and Escape with focus return. The repo test also changes the shell to a foreground job just before launch and checks that no launcher runs.

## Differences from the approved pictures

ImageMagick reports zero pixel differences for all five open popovers. The `context` diff is confined to the two animated Board Building glyphs at `10x101+614+140`. The context footer matches the approved picture. Other launcher failures use the actual launcher reason in the same body text slot, as agreed. The failure label for assistive technology is “Couldn’t resume coordinator,” without a new visible heading.

## Review notes

### Standards

Ready. The existing repo and global `machine!` tables now declare stopped, resuming, and failed transitions. The adapters use their returned launch effects. Fixed the new paths flagged by Clippy, including oversized functions and untyped test JSON. No lint exceptions, protected configuration, or launcher changes remain in the diff.

### Spec

Ready. Kept the change to the footer and its popover. The project-tab tooltip and Work approvals chooser retain their existing behavior. The native captures and fake-listing tests cover the approved design and the ticket's unchanged cases. This review does not cover the separate footer redesign or initiative coordinators.

### Risk

Ready. Stopped is a window launch observation, not notice authority. The tests assert that the repo shell still has no notice address and that the global authority report still serializes as `conflict`. The window checks the observed shell again before calling the launcher. The foreground-job race test proves that a changed shell never reaches the fake launcher. In-flight inputs do not launch again; Retry uses the same command and flags as Resume. The real launcher and the owner's window were deliberately not exercised. A live screen-reader run was not part of the native check.

## Final gate

Run in Herdr `t5gz` from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-c9s.2: ok
gates feat/docket-c9s.2-resume-popover: ok
```

`gates.json` records exit 0 for the exact gate command and HEAD `2279da8dd856598f9627820682fe664cef33c00e`. `docket check` returned `valid: true` with no errors and existing ticket warnings. The worktree is clean. No code or evidence was pushed.

No scratch windows or Sway instances remain. No child agents were started. Command terminals `t5fb`, `t5fd`, `t5fm`, `t5fn`, `t5fp`, `t5fw`, `t5g4`, `t5g8`, `t5gp`, `t5gr`, `t5gz`, and `t5jk` have exited.

## Try it

This is a native window. There is no browser preview unit, URL, database, walkthrough JSON, or video. The capture script in the build worktree seeds its own disposable repo and installs a fake Herdr client. While the worktree is available, run:

```sh
cd ~/dev/utils/docket-c9s.2-resume-popover
out=$(mktemp -d)
python3 .pi/capture-resume.py target/debug/docket "$out" after bare-shell-658-light resume-running resume-failed global-bare-shell
printf '%s\n' "$out"
```

Open the four PNGs to see the stopped, disabled, Retry, and global states. The capture does not open or drive your desktop window. For the full comparison, open `evidence/manifest.json` in this report's folder.
