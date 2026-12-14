---
id: docket-ir2
title: "Onboarding a repo that is not in the owner's config has no working path"
type: feature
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
close_reason: "init --adopt, one message for the half state, a warning outside the owner config, docket repo request, and Add or Decline in the window writing the owner config; state table, hostile record tests and gate pass."
---

2026-12-13: the we_go_next_dev coordinator onboarded its repo and got stuck on the last step; the owner asked why the repo never appeared. Its account, checked against what I could see:

1. The repo already had tickets/ (from an earlier foreman adoption), so `docket init` refused. Nothing documents what to do then; the coordinator hand-wrote docket.toml.
2. Nothing in `docket --skill` says who adds a repo to the owner's config. The coordinator filed a question asking the owner to add it. `question new` accepted it without warning, but the window shows questions only from configured repos, so the request could never reach the owner.
3. Before docket.toml existed, ready, check and capacity worked while `question ls` errored: a half state with no explanation.

## Acceptance
- [ ] `docket init --adopt` (or init itself when tickets/ exists and docket.toml does not): writes docket.toml for an existing tickets/ folder, taking the prefix from the ids found, refusing on mixed prefixes; never rewrites ticket files. Documented in init --help and README.
- [ ] One rule for a checkout with tickets/ and no docket.toml: every command either works or says the same thing ("run docket init --adopt").
- [ ] A command run in a repo that is not in the owner's config says so on stderr once per command that would need the window (question new, step create, hold, anything that notifies): "this repo is not in the owner's docket config; the window will not show this".
- [ ] The owner can see and act on a request to add a repo. Decide and state as a table: either the window shows an 'Unlisted repos' entry when a checkout under a configured parent, or one that has asked, wants adding (with an Add button that writes the config), or `docket repo request` records the ask somewhere the window reads without the repo being configured. The owner alone adds; an agent never edits the config.
- [ ] After the owner adds a repo the running window shows it without a restart (verify; if it already does, a test).
- [ ] `docket --skill` gets an onboarding section: adopt, check, request, what the owner does. Wording for the tickets skill goes to the skills coordinator.
- [ ] Rendered test with real clicks for the Add path in a scratch window; captures at 658 and 1198.
