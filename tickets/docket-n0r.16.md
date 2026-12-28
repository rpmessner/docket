---
id: docket-n0r.16
title: "Settings screen: choose the install setting"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: []
related: []
supersedes: []
discovered_from: docket-n0r.13
labels: ["design"]
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #642"
stage: "end"
---

## For you
On a project's settings screen, the Install row shows the install setting and lets you choose Always, Only for risky changes or Never, with Use template like the other rows. Today it says "Written in the project's instructions" and can't be changed there.

## Why now
docket-n0r.13 added the install setting to the command line only. The screen should match it.

## Touches
- The Install row of the settings screen

## Leaves alone
- How docket decides whether install applies (docket-n0r.13)
- When projects start using saved settings (docket-n0r.10)

## How to check
Open a project's settings, pick Only for risky changes under Install, preview and save: `docket settings show` reports install = risky. Use template brings back Always.

## Risk or cost
Small. One row on an existing screen.

## Visual change
Yes

## Details
Follow the other rows' choices, preview wording ("Install: Always → Only for risky changes") and changed count from docket-n0r.5 and docket-n0r.13.
