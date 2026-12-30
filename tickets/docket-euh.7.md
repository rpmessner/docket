---
id: docket-euh.7
title: "Drop the Dispatch launcher from docket's install preflight once skills deletes it"
type: chore
status: closed
priority: 2
parent: docket-euh
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-28
closed: 2026-12-28
close_reason: "Merged in #660: install no longer waits for the Dispatch launcher (contract v4)"
---

## For you

Docket keeps installing itself after the workflow scripts are deleted, instead of waiting forever for a launcher that no longer exists.

## Why now

Docket's install preflight, both the manual installer and the scheduled updater, waits until each consumer in the contract declares the current version. One consumer is skills' Dispatch launcher (launch.py, with docket_contract.py writing `~/.config/docket/consumer-contract/launcher.json`). Skills' sk-biw steps 2–4 delete launch.py, closeout.py and docket_contract.py once docket's old-route builds finish (instruction 0f5d44e14c5e on docket-euh). After that, nothing declares for the launcher. The scheduled updater has no override, so it would show "Waiting for fork" forever. Contract v3 (#659) is already released, and the launcher declares v2. Raised by skills t82n on 2026-12-28.

## Touches

The consumer list in `consumer_contract.json` and the install preflight: remove the Dispatch launcher consumer, and the launcher-only parts of the inventory, once skills has deleted the launcher. Update the README's consumer contract section and the "Waiting for fork" wording. The guard hook (dotfiles) stays a consumer.

## Leaves alone

The guard-hook consumer, the contract version history and released snapshots (a removal is a new version if the README's released-contract rule says so), and the commands themselves.

## How to check

- With no `launcher.json`, both the manual installer and the scheduled updater install a build whose guard-hook declaration is current.
- An existing `launcher.json` is ignored, not an error.
- The contract and installer tests cover both cases. The README no longer lists the launcher.

## Risk or cost

If this lands before skills deletes the launcher, the launcher could run against a docket it was never tested with. Merge it only after skills' deletion PR has merged.

## Visual change

No

## Details

Until this lands, manual installs can pass `--accept-behind launcher` once the launcher is gone. Tell skills (t82n) when it merges.

## Notes
- 2026-12-28 docket: Backlog: Deferred by request
