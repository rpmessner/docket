---
id: docket-dnc.30.7
title: "OS integrations behind a platform seam, ready for macOS"
type: task
status: closed
priority: 2
parent: docket-dnc.30
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 51 with the gate pin Ryan approved (question docket-q-14bc26e99fd8c69d). macOS not compiled; inventory in docs/platform.md."
---

## What to build
Ryan wants docket on macOS eventually: "let's make sure we're properly abstracting os integrations". Today OS-specific code is spread through the window and core: file watching (inotify through rustix), opening files and URLs, runtime and state paths (XDG), the theme source (Omarchy's colors file), the control socket location, screenshots, and calls to external programs.

## Acceptance
- [ ] An inventory of every OS-specific call, with file and line, and which are Linux-only
- [ ] One platform module (or crate) owns them behind small interfaces; a guard or lint fails the gate when OS-specific APIs are named outside it
- [ ] Linux behaviour is unchanged: the full gate passes and the window works as before
- [ ] A macOS column in the inventory: what each interface needs there, and what blocks a macOS build today (stated, not guessed: say what was and was not compiled)
- [ ] No macOS backend is written in this ticket
