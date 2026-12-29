---
id: docket-n0r.2
title: "Change project settings from the command line"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.1","dot-rqr"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #608: docket settings"
stage: "end"
---

## For you
You can change a project's settings from the command line, see what a change would do before saving, and go back to an earlier version. No project follows them yet.

## Why now
This is the first piece you can try, and the screen is built on it.

## Touches
- Where settings are stored on this machine
- Commands to show, change, preview, save and restore
- A saved copy of the rules for each build

## Leaves alone
- Every project's current behavior
- Other machines, which come later

## How to check
On a scratch project, change one setting, read the preview, save it, then restore the earlier version and see both in the history.

## Risk or cost
A new format that is awkward to change later. It carries a version number from the start.

## Visual change
No

## Details
Decisions 1-5, 35 (this machine only), 36-40, 43, 50.

Produces: settings, templates with versions, saved versions with who, when and why; a command that saves a build's rule copy; custom steps in the format, so later work can read them.

```mermaid
erDiagram
  TEMPLATE ||--o{ PROJECT_SETTINGS : "starts"
  DEFAULTS ||--o{ PROJECT_SETTINGS : "notices, cleanup, words only"
  PROJECT_SETTINGS ||--o{ SETTINGS_VERSION : "every save"
  SETTINGS_VERSION ||--o{ RULE_COPY : "copied from"
  BUILD ||--|| RULE_COPY : "saved at start"
```

- [ ] The save rules hold: a save writes exactly what the last preview showed, nothing saves while settings can't be read, and edits are lost only by discarding or saving
- [ ] The preview splits stricter (now) from looser (later builds), and names open pull requests and running builds affected
- [ ] A change whose direction is not obvious counts as looser
- [ ] Unreadable settings: the last good copy and its age. No copy: everything needs Approve
- [ ] A docket update alone changes no project's settings

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
- 2026-12-25 user: 2026-12-25 coordinator t805: names agreed with the dotfiles guard (dot-rqr, building): `docket guard paths --json` key `settings` = list of absolute paths (settings repository, local exceptions, rule copies, release records; protected at or under each); add `settings` to guard_paths_keys in consumer_contract.json. Merge verdict reason `settings_allowed`, accepted only with approved=true at the pinned head, never carried forward.
- 2026-12-25 user: 2026-12-25 coordinator t805: agreed with the dotfiles guard (dot-rqr round 2): every settings path (settings repository, local exceptions, rule copies, release records) lives under $XDG_DATA_HOME/docket or $XDG_CONFIG_HOME/docket. The guard refuses agent writes anywhere under those two folders when `docket guard paths` fails, so a path outside them would be unprotected then. Rule copies must not sit in build worktrees.
