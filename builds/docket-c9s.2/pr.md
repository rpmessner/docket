## Summary

Tickets: docket-c9s.2
Design: docket-c9s.2 docket-q-e019dddfbcc852bd aada37d2a44460ae83c244dcee1b70e9d2ad30fe577fc95dbd3b6a725a39da7a Popover
Visual change: docket-c9s.2/bare-shell-1198-dark: the footer reads "Coordinator: stopped" and its popover explains it and offers Resume (1198 dark).
Visual change: docket-c9s.2/bare-shell-658-light: the same popover at 658 light.
Visual change: docket-c9s.2/resume-running: while Herdr confirms the launch, the popover says so and the action is disabled.
Visual change: docket-c9s.2/resume-failed: when Herdr doesn't confirm, the footer reads "Coordinator: resume failed" and the popover offers Retry.
Visual change: docket-c9s.2/global-bare-shell: the All projects footer offers the same recovery for the global coordinator.
Visual change: docket-c9s.2/context: with the popover closed, only the stopped control shows in the footer.

When a coordinator's terminal is still open but nothing is running in it (a bare shell with the coordinator label), the footer used to show an agent chooser for the repo and an "unreachable" conflict for the global coordinator. It now says the coordinator stopped and offers Resume, which runs the existing `coordinator-start` path.

```diff
 coordinator link (docket-core, repo and global machine! tables)
-  states { ..., Ended, Starting, Focusing }
+  states { ..., Ended, Stopped, Starting, Focusing, Resuming, ResumeFailed }
+  any state        + BareShell => Stopped
+  Stopped          + Failed    => ResumeFailed
+  Stopped | ResumeFailed + Resume => Resuming / [Launch]
+  Resuming         + Resume    => refused: Busy
```

Stopped is something the window observes to offer a launch. It is never a notice address: the repo shell still has no notice address and the global report still reads `conflict`. The window checks the shell again just before launching, so a shell that started a job in the meantime is left alone.

## Try it

A native window; there is no preview to open. While the build worktree exists, the capture script seeds a throwaway repo and a fake Herdr client, and never touches your window:

```sh
cd ~/dev/utils/docket-c9s.2-resume-popover
out=$(mktemp -d)
python3 .pi/capture-resume.py target/debug/docket "$out" after bare-shell-658-light resume-running resume-failed global-bare-shell
printf '%s\n' "$out"
```

Open the four pictures: stopped with Resume, the disabled in-flight state, Retry, and the global footer.

## Evidence

Captures are native, in a private headless Sway, with made-up data, a fake Herdr listing and a fake launcher. Against the approved pictures the five open popovers differ by zero pixels; `context` differs only in the two animated Building glyphs on the Board.

Captured: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa 2279da8dd856598f9627820682fe664cef33c00e

- **Before:** the new repo input test fails on the base with `missing Coordinator: stopped`.
  **After:** `cargo test --locked -p docket-window input_tests::wake::resume` passes 13 tests: both roles with a stopped shell, one live coordinator, a conflict, no terminal; Resume, the disabled in-flight action, error details, Retry, confirmation, Escape with focus return; and a shell that becomes busy just before launch never reaches the launcher.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at 2279da8d.

Not verified: the real launcher (tests and captures use a fake one), a live screen-reader run, macOS.

## Merge Danger

**Door:** two-way

Revert the commit and the footer shows the chooser and the conflict again.

**Blast Radius:** footer

The coordinator link gains states in both the repo and global tables, so a wrong observation would show "stopped" for a coordinator that is fine; the guard is one labelled, idle shell in the repo's main checkout, rechecked before launch. Two open builds also change the footer (docket-xg4.29 renames its labels, docket-mrx will redesign the coordinator button); they merge after this.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
