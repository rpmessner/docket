---
id: docket-nwi.26
title: "Clear the cached Jev key when the screen locks or the user logs out"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Not needed: the owner picked A on docket-q-1cce55f83708e966; the 8-hour expiry from docket-zrv is enough, and the key need not clear on lock or logout."
---

## For you
If you want it: the TypeSafe key docket keeps for eight hours (docket-zrv) is also cleared when you lock the screen or log out, so the next command asks 1Password again.

## Why now
docket-zrv found the per-user keyring isn't cleared on lock and can outlive logout while Herdr or systemd processes run; it shipped an honest eight-hour expiry instead.

## Touches
A desktop-session hook (lock and logout signals) that invalidates docket's cached key.

## Leaves alone
The cache itself and its expiry (docket-zrv).

## How to check
Lock the screen, unlock, run a docket command that needs the key: 1Password asks again. Same after logging out and in.

## Risk or cost
Needs desktop-session integration; only worth it if a key on a locked screen matters.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
