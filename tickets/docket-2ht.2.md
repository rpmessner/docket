---
id: docket-2ht.2
title: "Local updater core: state machine, staged build and one-generation swap"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 320."
---

## For you
The updater's state table from the spec (Not enrolled, Checking, Building, Waiting, Ready, Activating, Retry, Current) as data with a pure step, plus staging: build a target revision in an isolated, unlisted checkout with the same locked installer, verify every component, and switch CLI, window, skills and tasks as one generation, or roll the whole set back. A running window is never relaunched by the updater; Ready waits for the click. Closed window: swap on disk and verify the next launch.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
A new updater module and CLI entry points; the macOS paired installer and the Linux install route reused, not copied.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Table-driven tests for every transition; stage a build in a scratch HOME and prove the running set is untouched until activation; inject a failed build and a failed activation: the previous generation is restored.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
No
