---
id: docket-wx5
title: "Question and pull request pictures load slowly: fetched one at a time from GitHub and forgotten after an hour"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Card pictures load six at a time, pinned pictures are cached without expiry (500 MB cap), kept in memory across questions, and read from a local checkout when available. Measured 6.5 s to 1.2 s cold with a fake; gate 0."
---

## For you
Pictures on a question or pull request card appear at once when you have seen them before, and within a second or two the first time, however many there are.

## Why now
You reported on 2026-12-14 that a question with many pictures fills in slowly. Measured cause: the pictures are not local. Each one is fetched from GitHub with a separate `gh` call (about 0.4 s each, measured), one after another, so a 16 picture card takes 6 to 8 seconds. The saved copy is thrown away after one hour, although every picture address is pinned to a commit and can never change, so the same card is slow again later. Switching to another question and back starts over.

## Touches
- Saved pictures never expire when the address is pinned to a commit (prune by total size, oldest first)
- Fetch several pictures at once, and the ones in view first
- Keep what is loaded when you switch between questions
- When the pictures' repository has a local checkout that contains that commit, read the file from disk and skip GitHub

## Leaves alone
- Which pictures a card may show (one GitHub origin, pinned addresses) and the size limits
- The approval rule that every pictured option must have loaded before you can pick

## How to check
Open a design question with 16 pictures for the first time: all are in within about two seconds. Close the window, open it again, open the same question: they are there at once, with no network. A test counts fetches: zero on the second open.

## Risk or cost
A bounded cache on disk (size cap to choose, suggested 500 MB). Reading from a local checkout must verify the commit and path so a local file can never stand in for a different picture.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
