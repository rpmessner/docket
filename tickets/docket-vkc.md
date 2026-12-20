---
id: docket-vkc
title: "Read the Jev key from 1Password"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-nwi.20"]
supersedes: []
discovered_from: docket-nwi
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 410."
stage: "end"
---

## For you
Docket can read the TypeSafe (Jev) key from 1Password, so a machine that keeps the key there needs no copy of it in a file.

## Why now
The owner step for Jev scoring (docket-s-782b7c34217e4512) asks for a key file, and docket as merged in #402 (docket-nwi.20) accepts only `key_file`. On the desktop the key lives only in 1Password, where pi already reads it at launch. Following the step as written means a second copy of the key on disk. Owner, 2026-12-19 in the docket-nwi issue chat: "yea we should have 1password integration".

## Touches
- The `[jev]` table in machine settings: a second key source naming a 1Password item reference, beside `key_file`.
- `crates/docket-core/src/jev.rs`: resolve the key through the `op` command when that source is set.
- The wording of the Jev key owner step, so it offers 1Password on machines that use it.

## Leaves alone
`key_file` keeps working unchanged. The opt-in list, what is sent to Jev, the scores and the ranking rule. Nothing on work_mac. pi's own key handling.

## How to check
- With the 1Password source set and the app unlocked, approving a ticket in an opted-in project records a Jev score, with no key file on the machine.
- With 1Password locked, `op` missing or the item absent: Go still succeeds, no request is made, and the ticket ranks as medium.
- Docket never prints, logs or stores the key or writes it to any file. Only the item reference is in settings.
- With only `key_file` set, behaviour is as before.

## Risk or cost
Docket starts another program (`op`) when scoring at Go, which can be slow or prompt for unlock; it must stay inside the existing 5 s deadline and never block Go. One small build.

## Visual change
No

## Details
Open for the build's spec: whether both sources may be set at once and which wins, and whether the resolved key is cached in memory for the length of one docket run.

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
