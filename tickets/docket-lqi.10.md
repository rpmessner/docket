---
id: docket-lqi.10
title: "macOS I: read pull requests from a desktop launch"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: ["docket-lqi.5"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-16
close_reason: "Merged as pull request 288 at ae268615: on macOS the git and gh children get inherited PATH plus Homebrew's folders, so a Dock launch can read pull requests; fake Dock-launch tests and GitHub's full macOS run passed. A live Dock read on work_mac waits for a real project there (tracked on docket-lqi)."
---

M9. Verify Git remote choice and bounded gh results from shell and Dock, including auth failure, missing tools and timeout.

Spec: docs/specs/macos.md. Slice table: builds/docket-lqi.1/report.md (Round 2). Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, asked for as one exact step.
