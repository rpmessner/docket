# docket-1ph.2 build report

## What changed

- [Owner deployment proposal](plan.md), at `~/dev/utils/docket/builds/docket-1ph.2/plan.md`. It covers the proposed account and core split, limits, pre-cutover checks, and rollback. Nothing was installed or changed on the host.
- `crates/docket-platform/src/owner_boundary.rs` exposes `check(checkout, common_dir) -> Verdict` for the future phone writer. Linux requires a private enrolled UID and store, trusted installed executables, a foreground PTY started by Herdr, and a private Herdr socket with the expected kernel peer. The verified core must report the calling PID as the terminal's live main program. The inherited terminal address is only a lookup key. Missing evidence returns `NotProved` with a reason; other platforms return `Unsupported`. The check does not start the core or grant a writer role.
- No phone write action, existing owner writer, receipt, or user-visible surface changed.

## Evidence

Built the scratch probe with `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-platform --features client --example owner_boundary_probe --locked`. Ran `sh scripts/prove-phone-owner.sh "$HOME/.local/bin/herdr-core" target/debug/examples/owner_boundary_probe` with Herdr Core 0.1.23. The wrapper uses rootless user, mount, PID, and network isolation. The namespace maps scratch bootstrap UID 0 to host UID 1000 and namespace UIDs 1–65536 to subordinate host UIDs starting at 100000. The owner process ran at namespace UID 1001 and the agent at UID 1002, with distinct groups and without capabilities. Only scratch paths and dummy data were exposed.

- UID 1002, in its own Herdr terminal, read a public fixture. The kernel refused connection to the owner socket, direct record and code writes, and a read of the dummy credential. The probe refused the owner operation. The original record remained unchanged.
- UID 1001 outside Herdr could read its store but got `NotProved`. A second Herdr core under UID 1001 got `NotProved` even while the enrolled owner core was healthy. These are additional refusal checks; neither stands in for the distinct-UID test.
- UID 1001 in the enrolled core got `Proved`. Owner `hc keys` input reached the probe, the second boundary check passed, and the scratch record contained the new value. The probe used the platform's atomic file writer, not a real question, step, or PR approval.
- The same enrolled core refused an outside store, a symlinked store, a writable store directory, and a writable socket directory.

**RED/GREEN.** `cargo test -p docket-platform --features client --test owner_boundary --locked` first failed at `NotProved(Unsupported)` vs. the expected owner-account refusal. The final test passed all fresh-process cases: label, terminal address, process name, SSH environment, `--owner`, and agent hook cue. The wrong-core scratch test separately failed against the version that checked only the Herdr executable and socket: the alternate core reached `PROVED: ready`. It passed after the authenticated socket's `terminal.get` response had to match the calling PID. Final focused Clippy, test, and scratch proof all passed.

## Review findings

- **Standards:** The first full gate found an ignored test and erased error in the cue test. Replaced both with an `io::Result` test that selects its assertion with a child-only marker. The text guard and the final full gate passed. The checker is a snapshot, with no state transitions to model.
- **Spec:** Fixed one Important finding: a live core under the right UID does not prove that it owns the calling terminal. The second-core RED/GREEN test covers the fix. The phone and the production deployment remain out of scope for this build.
- **Risk and focused security review:** Fixed one Important finding: a peer PID that isn't visible in the caller's PID namespace must be refused before interpreting it as a process identity. The check reads raw kernel credentials through `nix`, then converts the PID only if present. Focused tests and the full gate passed after the change; the zero-PID branch was checked against the API contract, not exercised with a separate cross-namespace fixture. The central safety fact was tested against real Herdr sockets and kernel credentials in the scratch deployment. The check cannot attest who holds the owner's credentials or whether an administrator forwarded the API or let agents run under the owner UID. Those are deployment checks. No open Critical or Important code findings.

## Final gate

Integration tip `40833877aa09603d4933ec455ff2bb578aa23583` was already an ancestor. The worktree is clean. Commits: `b861e408`, `e6946900`, `f765611d`, `436d4ebc`.

From the main checkout, the final gate ran in Herdr terminal `t4tr`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.2 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-1ph.2: ok` and `gates feat/docket-1ph.2-owner-boundary: ok`; exit 0. [Gate receipt](gates.json) pins HEAD `436d4ebc45ee07f7548f8bd82f9be7683d309d9c`. The only recorded gate command is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `docket check` reported no errors and existing work-branch and ticket warnings.

The three gate terminals (`t4sr`, `t4t9`, `t4tr`) have exited. The scratch cores and their terminals lived and ended inside the proof namespaces. No child agent, preview, or scratch window was started.

## Remaining work before rollout

The owner must approve and verify the proposal on a target host. The phone SSH and Herdr path, the real protected record store, and continuity of the desktop and coordinator workflows were not verified. Future inbox code must use the check before offering a write and again before saving. Keep phone writes off until the deployment and those callers are verified.
