---
id: docket-p9m.26
title: "Set a project's type (Production, Personal, Prototyping) from the window"
type: feature
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-24
closed: 2026-12-24
close_reason: "merged #592 as f179e051ec5ff2d460e494a42701ed79dba302c4"
stage: "end"
---

## For you
You can see each project's type in the docket window and change it there: Production, Personal or Prototyping. Each choice says in plain words what a pull request needs before it merges.

## Why now
The type decides whether work merges without your Approve, but the only way to set it is editing docket's project settings file by hand. The type shows only on pull request cards, so a project with no open pull requests doesn't show one. Four projects you chose as Personal on 2026-12-19 are not set that way today: ui-o-matic, wow-addons and we_go_next_dev have no type, so they count as Production, and form-engine is Prototyping.

## Touches
- A project type control in the window, showing the current type and what each type requires. Mockups first; the owner picks where it lives. The project picker, beside Park, is one candidate.
- An owner-only command for the same change, following `docket park --owner`.
- Writing the type to this machine's project settings, keeping comments and all other entries.

## Leaves alone
- What each type requires, and how merge verdicts are computed.
- Protected paths and one-way doors, which need Approve on every type.
- The types that projects have now. This ticket changes none of them.
- Other machines. Types are set per machine.

## How to check
- Change a test project's type in the window. Its pull request cards show the new type, and `docket pull show` uses the new rule without a restart.
- A project with no type shows Production. An unreadable or unknown type is shown as such, never as a valid choice.
- An agent shell can't change the type through the command or by writing the file.
- Comments and unrelated entries in the settings file are byte for byte the same after a change.
- If a local override file sets the type, the window shows the type in force, and a change takes effect.

## Risk or cost
A wrong switch from Production lets agents merge without Approve. The change needs a clear owner action that states this effect before it applies.

## Visual change
Yes

## Details
Owner, 2026-12-24: "we'll porbably need a way to set the project type in the interface (prototypeing or production/staging or whtatever they all are)".

The existing types are production, personal and prototyping. There is no staging type. Types are data in skills' `factory/factory.yaml` (skills `docs/specs/merge-types.md`, decision 1), so the control should list what that table defines, plus production, rather than a fixed list. The window's `ProjectType` enum currently knows only these three. Adding a staging type is separate work and an owner decision.

That spec keeps types in owner-only settings agents can't write (decision 5) and left "how the window edits them" to a later visual ticket. This is that ticket.

Starting points: `project_merge_settings` and `registry` in `crates/docket-core/src/config.rs` (reads `projects.toml`, then `projects.local.toml` over it); `crates/docket-window/src/pulls/view/project_type.rs` (card label).
