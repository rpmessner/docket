---
id: docket-dnc.35
title: "Guard tests must not inherit git's environment (git init inside a commit hook re-initialises the real repo)"
type: bug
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
close_reason: "Guard tests scrub GIT_* from subprocess environments; regression test with a linked worktree fails without the fix. Approved by the owner in question docket-q-612b2f5d8effd937."
---

## What happened
2026-12-13, found by the form-engine coordinator: scripts/test_guards.py (copied there from docket) runs 'git init --quiet <tmpdir>' in TextGuardTests.run_guard. Inside a commit hook git exports GIT_DIR, so the init re-initialised the real repository and set core.bare = true in the shared config, breaking every git command in the main checkout. docket has the same line. docket's hook does not run the gate today, so it is latent here.

## Acceptance
- [ ] Every subprocess the guard tests start runs with GIT_* removed from its environment
- [ ] A regression test runs the guard tests with GIT_DIR pointing at a scratch repo with a worktree and shows its config unchanged
- [ ] scripts/ is protected: the change needs the owner's approval
