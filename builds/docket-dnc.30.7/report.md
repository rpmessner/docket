# docket-dnc.30.7 — platform seam

Ready for coordinator review on `refactor/docket-dnc.30.7-platform-seam` in `docket-seam`. Clean checkout, hooks passed, no push. Local `main` is an ancestor; no pulls code touched. Recheck against current main before publication.

- `1598643835fdf7be92b22779d0ddae4a551ba3ce` inventory first, pinned to `0c97dcb` in `docs/platform.md`.
- `899fcdfc11a79973471899fc8f624a49baf5815e` shared `docket-platform` crate. Core gets just dependency-free path functions. CLI and wire enable `client` (endpoint, private PNG, local date). Window enables `window` (watch, confined evidence reads, desktop open, clipboard, theme, config, journal, server, GPUI startup and capture). No new external dependencies. Boundary discipline: transport and host mechanics moved, wire framing, snapshot restoration and app policy stayed with callers. `gh` and `hc` keep their tool owners; no `hyprctl` subprocess in the product. Future notifications belong beside desktop open, not implemented here.
- `8b6fb6466d539dbddb881ee2d0e749ffdd776000` workspace source scan in `crates/docket-platform/tests/boundary.rs`.

## Verification

- `cargo test -p docket-platform --test boundary --locked` exited 101 with `docket-core/src/seam_probe.rs: os::unix` and `UnixListener` for a planted `use std::{os::unix::net::UnixListener};`. Removed the throwaway file; same command passed. Also caught original integrations before migration.
- `cargo check --locked -p docket-core`, `cargo test -p docket-cli --no-default-features --locked` (63 passed), `cargo build --locked -p docket-cli`, `docket check`, `git diff 0c97dcb...HEAD --check` passed. `scripts/gate.sh` exited 0 on staged tree, 171 Rust tests including doctests, 0 failed or ignored. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (169 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.231s

OK
```

- Scratch `/tmp/dnc307.kfHuvv`, workspace 15 silent, isolated config/state/runtime, no hc in scratch PATH. PIDs 2878982 and 2896137, both closed. `ps` and `hyprctl clients -j` with every docket PID's `/proc/<pid>/environ` checked: no scratch match. On final binary a CLI-created scratch question raised the waiting count 1 → 2 at the next read after 0.5 s without input. After changing colors.toml, `ui shot` pixel (5,300) changed from (27,39,50) to (22,35,51). `ui send evidence seam-q-3b14044adc9ba345 1` showed proof.md and “Opened from the scratch repository.” in the captured drawer. Socket and PNG mode 0600, runtime subdir 0700. `ui events --summary` showed Inspect. External apps deliberately suppressed; did not exercise a real browser or clipboard.
- `rustup target list --installed` listed only `x86_64-unknown-linux-gnu`. No Apple compilation, no target installed. rustix 1.1.6 gates inotify and openat2 on `linux_raw_dep`; both need replacements. See macOS column in `docs/platform.md` for remaining runtime checks.

## Proposed protected guard (Ryan's approval required, not applied)

The workspace test already fails the gate on named violations. It scans sibling crates' production `src/**/*.rs`, skips fixture modules, normalizes whitespace, and checks a denylist. It cannot resolve generated names or unknown APIs. To protect the rule itself without maintaining a second list, insert these lines immediately before `exec python3 scripts/guard_text.py` in `scripts/guard-text.sh`:

```sh
printf '%s\n' '3a9b33241d27a8bd2d86ef22cda5036fb2e2c769b309a217fbcf8777acc8354a  crates/docket-platform/tests/boundary.rs' | sha256sum --check -
command /usr/sbin/mise exec -- cargo test --locked -p docket-platform --test boundary
```

This pins the test and forces target discovery even if removed from workspace defaults. Update the digest under review when adding e.g. notification API names. No protected scripts, guard files or lint tables changed.

## Standards

Reviewed `git diff 0c97dcb...HEAD` against AGENTS and the house baseline. Ready. Workspace lints inherited, no exceptions or dependency cycles, no new application state machine. No findings.

## Spec

Ready. Inventory, migration, gate tripwire, Linux gate and live checks covered. Declined to judge macOS compilation (target absent) or notification behaviour (separate ticket). No findings.

## Risk

Ready. Key safety fact (level 5): the installed CLI could still read the new server after capture, returning `[2896137,"probe","Evidence","seam-q-3b14044adc9ba345"]`. No wire schema change. Watch replacement, confined evidence routes, journal rotation and CLI-only dependency checks passed. Before merge rerun `scripts/gate.sh` on the combined branch. The scan is lexical, not a substitute for review. No confirmed regressions.

Findings: Standards 0 / Spec 0 / Risk 0.
