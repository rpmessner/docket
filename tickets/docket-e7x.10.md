---
id: docket-e7x.10
title: "Mac updater cannot build when cargo is an asdf shim, and enroll accepts the desktop name in another case"
type: bug
status: closed
priority: 1
parent: docket-e7x
blocked_by: []
related: ["docket-e7x.4"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #572 as a5751790fc4e28bc9d7ef7030dffb44ab68a28a3"
stage: "end"
---

## For you
A Mac whose Rust comes from asdf updates docket by itself. Today every scheduled build on work_mac fails, and you have to install by hand.

## Why now
2026-12-23: with the checkout at 12579cc5 and a fresh enrollment, work_mac still reports stage "failed", error "build". docket-e7x.4 made the log show the reason:

    Build command failed: ~/.asdf/shims/cargo install --path crates/docket-cli --locked --root <updater>/build-<id> --force
    exit 127
    ~/.asdf/shims/cargo: line 4: exec: asdf: not found

Enrollment records `shutil.which('cargo')`, which here is an asdf shim. The shim runs `asdf`, which is not on launchd's default PATH (`/usr/bin:/bin:/usr/sbin:/sbin`). docket-e7x.4 checked that a recorded absolute cargo path works under that PATH, but not a version manager's shim.

## Touches
`scripts/bootstrap`, `scripts/enrollment.py` and `scripts/updater.py` (protected paths; the owner approves the pull request):
- Make the scheduled build work when cargo is a version manager's shim. Recording only the real cargo path is probably not enough: cargo finds `rustc` on PATH, and that is a shim too. Either record the real toolchain folder and put it first on the build's PATH, or record what the shim needs.
- At enrollment, run the recorded cargo and rustc under launchd's PATH, and refuse with a plain message if either fails.
- Compare the alias with the pinned desktop's name ignoring case. `desktop` was refused, but `Desktop` was accepted.

## Leaves alone
What the updater may fetch, build and replace; the check-in wire format; Linux.

## How to check
- A test with a cargo shim that needs a program missing from launchd's PATH: enrollment either records a toolchain that builds under that PATH, or refuses and says why.
- A test where `rustc` is only reachable through a shim: the scheduled build still finds it.
- Enrolling with alias `Desktop` against a desktop named `desktop` is refused.
- Then an owner step on work_mac: update main, revoke, and enroll as `work_mac`. This desktop's check-ins show `work_mac` current or ready to relaunch, and the stale `desktop` and `Desktop` entries are cleared or explained.

## Risk or cost
Medium: the updater builds and installs code unattended, and this changes which toolchain it runs.

## Visual change
No
