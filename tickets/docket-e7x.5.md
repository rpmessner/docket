---
id: docket-e7x.5
title: "An unlinked project can keep its design pictures on the machine"
type: feature
status: closed
priority: 1
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #539 as e12b2cbd12afd04eed3416b0f75d028b1688228b"
stage: "end"
---

## For you
A project can be set to keep its design pictures on the machine: its design questions take local pictures under the ticket checkout, show them in your window, and give design approval on your pick, with nothing pushed to the project's remote.

## Why now
Reported 2026-12-21 by the Mac checks session for a project on another machine (kept generic: the repo is public). The owner decided that design pictures for that project stay on the machine and show only in docket; nothing goes to its team repo. A design round there finished with local pictures and waits on this. Docket already keeps pictures local, but only for a linked project (docket-3tw, `evidence::Source::for_repo` picks Local only when `Repository::code_link` is set); this project is not linked, so its design questions demand pinned pr-assets URLs on its origin.

## Touches
- A project setting that selects local pictures for an unlinked project, read by `evidence::Source::for_repo`. Linked projects keep Local as today; every other project keeps PrAssets unless set.
- The design question rules for that project: evidence is relative PNG paths under the ticket checkout (`builds/<ticket>/...`), using the existing local checks (`evidence::valid_local_path`, `open_local`), and a pick records design approval as it does for pr-assets pictures.
- The window shows them the way it already shows a linked project's local pictures.

## Leaves alone
The pr-assets path for every other project; the linked-project behavior; the dispatch side (closeout's design-round retire and design-question step use the local path for such a project), which is the skills repo's and is filed there by that machine's skills coordinator.

## How to check
Tests: in a project set to keep pictures local, a design question with local PNG evidence under `builds/<ticket>/` is accepted, a pr-assets URL is refused, a path that escapes the checkout or is not a PNG is refused, and a pick gives design approval for the build; an unset unlinked project still requires pr-assets URLs; a linked project is unchanged. The setting is reported by whatever lists project settings for consumers (see docket-nwi.35), so the guard hook knows it.

## Risk or cost
Small to medium: one setting and a branch in the source choice. The setting is a new key consumers read; it lands under the contract docket-nwi.35 introduces.

## Visual change
No

## Notes
- 2026-12-21 user: Coordinator: when this merges, send work_mac/t28 the merge head and the exact setting name; the Mac's skills side (its ticket sk-103 on that machine) is held on it. The Mac then needs docket at that head: an owner install step unless docket-e7x.4 (updater build under launchd) has landed by then.
