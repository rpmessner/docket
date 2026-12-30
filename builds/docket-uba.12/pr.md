## Summary

When foreman merges docket work, docket now installs itself and reopens the owner's window on the new version, with no coordinator. A finish that leaves out a required step gets a refusal foreman can act on without reading prose.

```text
.agents/closeout.toml   (new, protected path)
  target  = "main"
  install = sha=$(git rev-parse HEAD) && RUSTC_WRAPPER= DOCKET_SOURCE_SHA="$sha" CARGO_BUILD_JOBS=4 nice -n 19 python3 scripts/install.py \
            && "${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin/docket" ui relaunch "$sha"

docket ui relaunch <sha>            # runs from the freshly installed binary
  find the owner's window (PID verified over its control socket)
  wait while any registered project's write lock is held
  start the new window detached (own process group and session) on the old window's workspace, no focus
  wait for it to report source_sha == <sha> on that workspace
  take every project's write lock, re-check the new window, stop the old window, release the locks
  publish the install receipt
  exit 0 only then; otherwise non-zero with a reason, leaving the old window running
```

```diff
 not_allowed refusal of a merged finish
-  Required after-merge commands not reported: {"task install"}.
+  <sentence>
+  missing: "task install"            # one line per missing command, JSON string
 finish merged with after_merge omitted or empty, in a project with known after-merge steps
-  ticket waits in Review for a coordinator
+  the same not_allowed refusal; the run stays open for a corrected finish at the same approved head
```

The install string and the refusal format were agreed with foreman's coordinator. Foreman runs exactly the string it reads at the merge commit, with `sh -c` in the main checkout and a 30-minute process-group timeout, and reports the same string back. The docket project has no saved install step or custom steps, so this file alone sets the required command. `docs/coordinator.md` now points coordinators at `docket ui relaunch` too.

Tickets: docket-uba.12

## Evidence

- A scratch run of the exact `sh -c` line used the real `scripts/install.py` against a Cargo recorder. The wrapper was cleared, the build used 4 jobs at nice 19 and the checkout's commit, and the freshly installed binary ran next.
- Scratch Hyprland window, never the owner's:
  - the relaunch waited on a write lock that was already held and on one taken late;
  - the new window opened quietly on its workspace with no initial focus, even when the caller had no Hyprland variables;
  - it reported the new commit and published the next receipt generation;
  - it kept running after `SIGKILL` to the caller's process group.

  No scratch window was left behind.
- With no window, the relaunch refuses. A window at the wrong commit is refused too, leaving the old window and receipt intact.
- Recorded conversations cover an omitted, empty or wrong `after_merge` refused with `missing:` lines, then a corrected finish at the same head that closes the ticket. `docket pull show` still needs the owner's Approve for `.agents/closeout.toml`.
- `cargo test -p docket-cli --no-default-features --test connect`: 41 passed. The core, CLI, platform and window suites pass, along with workspace Clippy with `-D warnings` and the format check.
- `scripts/gate.sh` passes in full at the head with an empty private `XDG_DATA_HOME`.
- No live foreman run or real install was attempted.

Nothing to try by hand on the real window: the first foreman merge of docket work after this lands does it.

## Merge Danger

**Door:** two-way. Removing the file returns docket to coordinator installs.

For a few seconds during a relaunch, the old and new windows run side by side. If the relaunch can't verify the new window, the old one keeps running and foreman's finish is not sent. If the owner has closed their window, the install still happens, but the relaunch fails and the run waits.

**Blast Radius:** docket installs and the owner's window. `.agents/closeout.toml` is a protected path, so this needs the owner's Approve.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
