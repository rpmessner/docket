---
id: docket-2ht.4
title: "Enroll once: consent, revocation and removal for the local updater"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 325."
---

## For you
Setup explains the source, automatic building of new code, the click-to-relaunch, reporting and revocation, and asks once. my_mac asks first; on work_mac only the owner enables it. Without consent, show "Automatic updates not enabled" and count the rollout incomplete. Revocation stops pending work before activation; removal cancels enrollment and its schedule first. The grant covers fetching, building, activating declared components, relaunching docket on the click and minimal status, nothing else.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
Setup and removal in scripts/bootstrap and the updater's enrollment record.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Enroll, revoke mid-build (no activation), re-enroll, remove: nothing scheduled remains; pairing or a past install never implies consent.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
No
