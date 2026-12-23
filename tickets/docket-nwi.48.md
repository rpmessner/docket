---
id: docket-nwi.48
title: "The consumer-contract warning prints on every docket call until dispatch declares a version"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-22
close_reason: "Merged in #525: the consumer-contract warning prints at most once a day"
stage: "end"
---

## For you
Docket stops printing the 'dispatch launcher declares no version' warning on every command. It warns once a day, or only where a coordinator reads slots, and still says what to update.

## Why now
2026-12-22: after main 789724f3 was installed, every docket call prints 'warning: dispatch launcher declares no version; Docket needs consumer contract version 1 …' (crates/docket-cli/src/consumer_contract.rs). Foreman and skills coordinators both reported it. The skills declaration (sk-xr6.73) can't land yet: it waits for docket-nwi.47, the contract that lists the fields dispatch reads. So the warning stays on every call for days, in every repo.

## Touches
crates/docket-cli/src/consumer_contract.rs: rate-limit the warning (a stamp in docket's user data folder, once per day per consumer), or show it only on the commands a consumer actually uses.

## Leaves alone
The contract check itself and its required version; the declaration file format.

## How to check
- With no declaration, the first docket call of the day warns, and a second call that day is silent.
- A wrong version still warns as today.
- A test pins both.

## Risk or cost
Low.

## Visual change
No
