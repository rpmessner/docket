---
id: docket-dnc.19
title: "Keep builds fast as the dependency tree grows"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #27: CLI-only builds skip GPUI (cold 3.4 s vs 26.4 s; CLI edit 0.17 s); dev profile line approved by Ryan; sccache on per machine via dotfiles (second cold build 20.4 s vs 30.2 s); mold dropped, rust-lld is the default linker"
---

## What to build
Ryan, 2026-12-13: rapid prototyping in Rust feels fine so far; he wants runway before compile times pinch. GPUI took the lock file to 636 crates.

1. Measure first and record the numbers in the report: cold build, no-change build, and a one-line edit in each of docket-core, docket-cli and docket-window (`cargo build --timings`), plus the gate's wall time.
2. Share compiled dependencies across worktrees with sccache, so a new build session does not compile GPUI from scratch. Not a shared target directory: parallel builds would contend for its lock.
3. Keep GPUI out of command-line work: `docket ui` behind a feature flag or in its own binary, so a change to a CLI verb neither compiles nor links the window. The installed `docket` still offers `docket ui`.
4. Faster linking and lighter debug info for development builds (mold; line-tables-only or split debug info).
5. Measure again; state the before and after.

Ask first: the two packages need Ryan's password (`sudo pacman -S sccache mold`); the profile and linker settings sit in the workspace Cargo.toml and .cargo/config.toml beside the protected lint tables, so send the exact lines to the coordinator before committing them. Cranelift for dev builds is held in reserve; do not adopt it here.

## Acceptance
- [ ] Before and after numbers for each measurement, on this machine
- [ ] A fresh worktree's first build reuses cached dependencies (shown by sccache statistics)
- [ ] Editing a CLI verb does not rebuild or link GPUI
- [ ] `scripts/gate.sh` passes and the installed `docket ui` still opens
