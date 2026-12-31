---
id: docket-yfx
title: "Docket asks GitHub only when something happens"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "Merged in local main: docket no longer polls GitHub for data it does not use, and the tests are signed out of GitHub. After the restart, foreman's connection made no GitHub calls in 50 seconds."
---

## For you
docket stops asking GitHub over and over. It asks when something happens, so Approve and pull request details keep working.

## Why now
On 2026-12-30 at about 22:51 EST GitHub refused docket's reads as over the rate limit. Approve failed on pull request 720 and the owner had to merge it by hand.

## Touches
- docket's connection to foreman, which lists open pull requests in every project about every 18 seconds, even with nothing building.
- The window's list of recently closed pull requests, seen repeating about every 15 seconds.

## Leaves alone
- Pressing Approve or Retry still reads GitHub right away.
- How soon a dragged ticket starts, and how soon foreman hears an answer.

## How to check
- Reproduce first: with docket connect running and nothing building, count its GitHub calls for a minute. Today that is about 21, seven projects three times.
- With no open pull request anywhere, an hour of docket connect plus one window makes no GitHub calls after the first read, unless the owner opens or refreshes something.
- With one pull request open, only that project is read, no more than once every five minutes. Merge it on github.com and docket notices within five minutes, or at once when its window is brought to the front.
- Checking for tickets to start makes no GitHub calls.
- After GitHub refuses for the rate limit, neither asks again until the reset time, except when the owner presses Approve or Retry.
- A ticket moved to Ready still reaches foreman within a few seconds.

## Risk or cost
Small to medium. Reading less often can show an old pull request state for longer, so merge checks must still read fresh.

## Visual change
No

## Details
The owner asked on 2026-12-30: "do we really have to ocntinuously poll the api?" No. Read GitHub only when:
- a run opens, updates or merges a pull request;
- the owner opens a pull request, presses Approve or Retry, or brings the window to the front;
- something is about to merge, always with a fresh read;
- a pull request is known to be open, as a slow catch-up for changes made on github.com.

For the catch-up, prefer a read GitHub answers with "not changed", which its REST API does not count, over listing everything again. Do not depend on GitHub sending events to this machine.

Seen on docket 7c2725b7. A 50 second sample caught docket connect running gh pr list for all seven projects every round, with a limit of 1,000 and the changed files, checks and body of each. If only build slot ranking needs these reads, removing build limits (docket-uba.17.6) would end them too. Check that, but do not wait for it.

Not explained: GitHub's own counter read about 1,460 of 5,000 while it was refusing. docket-s24 cut the window's use on 2026-12-25; it did not cover the foreman connection.
