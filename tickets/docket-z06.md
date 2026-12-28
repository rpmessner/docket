---
id: docket-z06
title: "Scripts get a stable answer from docket, refusals included"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-q9m"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #655: script contract v2 with refusal codes scripts can rely on"
stage: "end"
---

## For you
Docket promises the build scripts a fixed set of commands, and answers each with data, including when it says no. Rewording a message in docket can no longer break a build.

## Why now
You asked for a sane API between docket and the build scripts for now. Docket has a consumer contract, but it covers only some reads and the instruction commands. Refusals are English text: sk-xr6.122 has to compare a sentence word for word to learn that there was nothing to withdraw.

## Touches
- `docket contract` and its version
- What commands print with `--json` when they refuse

## Leaves alone
- What each command does and who may run it
- The text people see without `--json`
- Moving any script code into docket

## How to check
Change the wording of a refusal in docket: every script test still passes. Remove a promised field: docket's own tests fail before it can be installed.

## Risk or cost
Low to medium. Scripts already installed match today's text, so it must keep working until skills has switched.

## Visual change
No

## Details
Contract v1 lists fields for `ready --go`, `capacity`, `slot`, `stalled`, `model-defaults` and the instruction commands. The scripts also call `show`, `ls`, `update`, `hold`, `release`, `note`, `close`, `doc path`, `stage`, `repo rules`, `repo review-routing`, `settings rule-copy`, `question`, `message`, `coordinator`, `check` and `pull` (`show`, `verify-design`, `check-body`).

- [ ] A refusal with `--json` carries a short fixed code and the message, for example `no_matching_ask`, `not_found`, `owner_only`, `unknown_command`
- [ ] Codes separate "nothing to do", "not allowed", "wrong arguments" and "docket failed"
- [ ] The contract lists every command the scripts and foreman call, with the arguments, fields and refusal codes they rely on. Take the list from the callers, not from this ticket
- [ ] A docket test fails when a listed command, field or code disappears
- [ ] Existing text and exit codes keep working until the launcher and guard hook declare the new version; follow the README's rollout rules
- [ ] Only what callers use is promised. Everything else may still change freely

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: [instruction 68e3ebf2f9af] Withdraw both cards you just filed, docket-q-0c8712b8dfa85957 and docket-q-0a38069e6a0b2399, unless the owner has already answered them. The plan they approved settles both, and they told owner-chat the cards contradict it. (1) docket-z06: the plan says Triage keeps going, and docket-8xg.1 needs docket-z06, so docket-z06 carries on as normal and merges once the owner approves its pull request. Keep installing by hand until skills declares contract version 2; owner-chat has asked skills for that small change. (2) docket-nwi.70: it only serves parked script work, and the plan finishes only work that fixes lost work or stuck merges. Stop it at a clean committed point, keep its branch, and hold it with the reason "waiting for the owner to decide after the sk-biw trial". (3) docket-8xg.1: do not merge its new paused status until skills confirms that go-state.py accepts it. For the rest of the trial, when the plan already covers a case, apply it and report; if it is unclear, ask owner-chat before filing a card for the owner.
- 2026-12-27 user: [instruction 68e3ebf2f9af acting] withdrawing both cards; stopping nwi.70; noting 8xg.1 merge condition
- 2026-12-27 user: [instruction 68e3ebf2f9af done] withdrew docket-q-0c8712b8dfa85957 and docket-q-0a38069e6a0b2399; nwi.70 told to stop at a clean commit and held with the trial reason; 8xg.1 noted not to merge paused until skills confirms go-state; z06 continues
