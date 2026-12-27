---
id: docket-d6j
title: "Wayfinder: full project settings instead of three fixed types"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-24
closed: 2026-12-25
close_reason: "Planning done: the spec and design pack merged in #598 (159a86c5), approved in docket-q-b9f60f3566fe6a31. Part one is filed as docket-n0r, with linked sk-04s, dot-rqr and fm-0v5.31."
---

## For you
An approved spec, with a screen mockup you picked, for a full settings screen per project. It replaces the three fixed project types with settings you can change: stages, approvals, branches, releases and the other rules a project needs. Nothing is built from this map.

## Why now
Owner, 2026-12-24: "i'd like to instead of having generic presets that have a handful of differences, we hav ea full porject settings interface that will be able to allow us to customize the stages and approval gates and branches/releases", then "i feel like there's a lot of 'i dont' know that i need it, but i actually need it' on the bone here". The type control that shipped the same day (docket-p9m.26) only picks one of three types.

## Touches
Planning only: decisions, research, mockups, then one spec and design pack.

## Leaves alone
All code. How merge verdicts work today. Each project's current type.

## How to check
The owner approves the spec and has picked a mockup of the screen. Every setting in it names where it is stored, who may change it and what reads it.

## Risk or cost
Planning time. The later build touches merge approval, so a wrong default could let agents merge without Approve.

## Visual change
No

## Details

### Destination
An approved spec and design pack for project settings, ready to split into build tickets.

### Map notes
Domain: docket settings, skills factory stages, dotfiles guards, foreman runner. Skills to use: grilling, domain-modeling, prototype, design-pack.

Where a project's behavior is set today (read 2026-12-24):
- Merge approval: `type` and `protected_paths` in the owner's `projects.toml`. What each type requires is `merge-types` in skills' `factory/factory.yaml`.
- Stages: one `blueprint` in skills' `factory/factory.yaml`, shared by every project. The foreman runner reads the same file.
- Branches: `work_branch`, `work_branch_epic`, `work_branch_until` and `release_branches` in each repo's `docket.toml`. The same file holds `records_merge`, `advisory_checks` and the document rules.
- Build limits, project order and parking: docket's `config.toml`.
- Checks to run: each repo's instructions and the build brief.
- After a merge (install, relaunch): written instructions, for docket `docs/coordinator.md`.
- The files can disagree: `projects.toml` points foreman at `foreman.old`, `config.toml` at `foreman`.

Earlier owner decisions this may reopen: docket stays out of release merges (docs/specs/merge-strategy.md, decision 2); types live in owner-only settings on each machine, never in the repo (skills docs/specs/merge-types.md, decision 5); guard changes always need Approve (same, decision 6).

Related: docket-fn8 (how docket differs per machine) and skills sk-0kq (models and accounts per session type).

### Decisions so far
Round 1, all eight recommendations accepted (docket-q-7cdecb79205f96d9, 2026-12-24):
- Planning ends with an approved spec and picked mockups, before any build.
- The three types become starting templates; every setting is editable and changes from the template show.
- Stages can be turned on or off, with rules for when each runs and custom steps at fixed points. No free-form editor.
- Always on: agents can't change settings, merges are pinned to the checked commit, guard changes need Approve.
- docket may run release paths, off by default, with an approval setting per step. Reverses merge-strategy decision 2.
- One set of settings per project across machines, with small per-machine exceptions. Work projects stay on the work Mac.
- A stricter rule applies at once; a looser one only to builds started afterwards.
- In scope: after-merge steps, approval by risk, checks, public repo rules, notices, and preview, history and undo. Model choice stays with skills sk-0kq.
- Which approvals can a project set, and when does each one apply? (docket-d6j.3): Go, design pick, Approve and try it first are settings; Approve gains "only for risky changes" with a checklist per project; the strictest rule wins.
- What controls each project today, and what blocks per-project stages (docket-d6j.1, accepted 2026-12-24): rules sit in five places, all projects share one stage table, and no build records the rules it started under.
- Project settings you may need but have not named (docket-d6j.2, accepted 2026-12-24): the main gap is after the merge: what is live, undo that pauses releases, holds, and checks that did not run.
- Which stages can a project turn off, and where can it add its own steps? (docket-d6j.4): design, review, try it, the wait for Approve and install are optional; at least one check always runs; skips are logged; custom steps are commands before the pull request and after the merge.
- What happens after a merge (docket-d6j.5): each project lists targets with a release step, a check and an undo step; the approved commit moves between them; undo pauses automatic releases.
- Which checks, public repo rules and notices can a project set? (docket-d6j.6): checks are enforced from a list, must-pass or warn-only, and can name a machine; one owner-only override per check and commit; three notice levels; cleanup after 14 days.
- Where settings are stored and when they apply (docket-d6j.7): a private repo docket writes, with local exceptions per machine; each build keeps a copy of its starting rules and the stricter set wins at merge; unreadable settings mean Approve on everything.
- What does the project settings screen look like? (docket-d6j.8): layout D, the path of steps with "What will happen" examples under each step, opened from the Projects menu.

### Not yet specified
- Moving today's settings into the new one without changing any project's behavior.
- How far defaults for all projects reach.
- Whether the foreman runner needs its own changes first.

### Out of scope
- Choosing models and accounts per session: skills sk-0kq.
- A free-form workflow editor.

## Notes
- 2026-12-24 docket: Backlog: Created without an approved epic
- 2026-12-25 user: Last round answered "yes to all" (docket-q-a92fd499cdb19042, 2026-12-25): types move over unchanged after a before-and-after check; unreadable types become Production; defaults for all projects leave merging rules alone; new projects start from Production; the runner skips projects whose stages differ from their template; build order is approvals and stages, then checks and notices, then releases. Nothing is left under Not yet specified. Spec: docs/specs/project-settings.md. Design pack: docs/specs/project-settings.design.md. Both wait for the owner on docket-q-b9f60f3566fe6a31; not committed yet.
- 2026-12-25 user: [instruction d2eab5dfc2e1] Publish the approved planning documents in a docs pull request, documents only: docs/specs/project-settings.md and docs/specs/project-settings.design.md (approved in docket-q-b9f60f3566fe6a31), both uncommitted in the main checkout. Do not build anything from them and do not split them into tickets: the map session is doing that, with a separate question to the owner. Keep docket-d6j open until those tickets are filed.
- 2026-12-25 user: [instruction d2eab5dfc2e1 acting] docket-q-b9f60f3566fe6a31 accepted; publishing the two specs as a docs PR
- 2026-12-25 user: [instruction d2eab5dfc2e1 done] Docs PR https://github.com/rpmessner/docket/pull/598 opened (two spec files only); docket-d6j left open
- 2026-12-25 user: Breakdown accepted (docket-q-8d5e012a7f6c8fcb) and filed in Backlog: epic docket-n0r (10 tickets), linked skills epic sk-04s (5), dotfiles dot-rqr, foreman fm-0v5.31. Tickets live in one repository each, so 13 pieces became 17 tickets. Parts two and three get their own breakdowns from the spec.
- 2026-12-25 user: [instruction 6bfcd6c10fff] Close docket-d6j only, once pull request 598 (the spec and design pack) is merged: the spec is approved and part one is filed as docket-n0r, sk-04s, dot-rqr and fm-0v5.31. Commit the new ticket files in docket with the usual records pull request. Start none of them: they wait in Backlog for the owner.
- 2026-12-25 user: [instruction 6bfcd6c10fff acting] PR 598 merged (159a86c5); part one filed as docket-n0r
- 2026-12-25 user: [instruction 6bfcd6c10fff done] docket-d6j closed; records PR https://github.com/rpmessner/docket/pull/599 opened with 28 ticket files; no n0r ticket started
