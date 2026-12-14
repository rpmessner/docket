---
id: docket-btb
title: "The global coordinator is told only about configured repos, never a scratch repo"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Notices go only to repos in config and their linked worktrees; an unlisted repo resolves to NotConfigured and nothing is sent by any path; reproduced before and after; gate passes."
---

2026-12-13: a build answered a fixture question with the docket command line in a throwaway repo under /tmp. The command read the owner's real config, found no entry for that repo, fell back to the global coordinator address, and delivered '[docket question map-q-...] answered' to the real coordinator terminal: a fake merge approval for a pull request that does not exist. The coordinator's own verification caught it; nothing was merged.

The fallback is too wide: 'global' should mean the default for the repos listed in config, not for any git repository on the machine.

## Acceptance
- [ ] Reproduce: a scratch repo outside config, real-shaped config with a global coordinator and a recording hc; answering there sends a notice today.
- [ ] Coordinator resolution for a repo that is not in config's repos list (nor a linked worktree of one) returns no route; the command line and the window deliver nothing and say 'not a configured repo' once, without error.
- [ ] Label and sole-session resolution still work for an unconfigured repo only if the owner opts in (decide and state; default no).
- [ ] The same rule for Go wake-ups, answers, pull request notices and triage notices.
- [ ] Spec decision 22c and README updated.
