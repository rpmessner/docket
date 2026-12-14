---
id: docket-bgn
title: "capacity lists held tickets as next to start"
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
close_reason: "capacity next uses the same pickup classification as ready --go: only unclaimed approved work; excluded counts by reason; tests and gate pass."
---

Reported by the dotfiles and skills coordinators, 2026-12-13; reproduced in skills on the installed build (Split desk at #92): `docket capacity --json` returned next = [sk-nda.8, sk-0x2, sk-9ro.7, sk-nda.9] while `docket hold --list --json` and `docket ready --go --json` showed all four as held. The skills launcher trusts next, so a held ticket could be started without a release.

## Acceptance
- [ ] Reproduce at the command line seam: a Go-marked ready ticket with a hold appears in capacity's next.
- [ ] next contains only tickets whose pickup is unclaimed: not held, not waiting on the owner (an open step or owner hold), not building. Derive it from the same pickup classification ready --go uses; no second rule.
- [ ] The window's build limit display and any 'next' it shows agree.
- [ ] capacity --json says how many approved tickets were left out and why (held, waiting on owner), so a coordinator can tell an empty next from nothing approved.
- [ ] Tests for held, owner step, building and unclaimed; spec line for what next means.
