---
id: docket-n0r.13
title: "Install can be turned off or limited to risky changes, and repo rules answers it"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.5"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "Install setting (always|risky|never) and an install row in repo rules; merged in #629. Follow-up: the settings screen's Install row."
stage: "end"
---

## For you
A project's settings say whether a merge is installed: always, only for risky changes, or never. That's decision 12 of the settings spec. `docket repo rules <ticket> --json` answers it as a stage row, so close-out can skip an install the settings turn off.

## Why now
Skills asked for it (sk-04s.12: installs follow project settings). Skills' close-out skips an install when answer.stages[] has stage "install" with applies false and why.value never or risky. Docket has no install setting and no install row today (`docket settings show --json` lists go, design_pick, design, review, visual_skips_review, try_it, approve), so the skip can never fire.

## Touches
- The settings model: an `install` setting (always, risky, never), template values per decision 12, preview direction (never is looser), history
- `docket settings change install=…` and `settings show`
- The rules answer: a `Stage::Install` row after integrate, decided like try_it from the setting and the change's risks
- `docket contract --json`, if the stage list is declared there

## Leaves alone
- How close-out installs (skills)
- The settings screen. If it needs an install row, that's a separate ticket after docket-n0r.5.

## How to check
Tests: each template's install value; `install=never` previews as looser; repo rules gives stage install with applies false for never, false for risky with a non-risky change, true for always; the contract lists the stage.

## Risk or cost
Small; nothing follows settings until docket-n0r.10.

## Visual change
No
