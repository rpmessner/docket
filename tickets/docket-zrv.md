---
id: docket-zrv
title: "Ask 1Password for the Jev key once per login, not once per docket command"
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
close_reason: "Merged as pull request 428."
stage: "end"
---

## For you
1Password stops interrupting you: docket asks for the TypeSafe key once, then reuses it until you log out or it expires.

## Why now
Since docket-vkc, each docket command is a new process and asks op again. Builds and coordinators run docket constantly, so 1Password keeps prompting you.

## Touches
How docket's Jev settings get the key (key_ref path in docket-core jev.rs); one new place the key is kept between commands.

## Leaves alone
key_file; scoring itself; the 5 s budget; failures still never stop Go.

## How to check
After one unlock, run docket check and docket go from several shells and builds for an hour: 1Password prompts once. Lock the session or let it expire: the next command asks once again. The key never appears in env, logs, files or command output.

## Risk or cost
Every same-user process can reach the kept key, including builds. An environment variable spreads furthest (every child process inherits it; env dumps and crash reports show it). The kernel keyring is read only on purpose.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-f578d7fa9bf047ce): A, kernel keyring for the login session, expiring after 8 hours. Builds use keyctl's user session keyring; the key is never in env, files or output.
