---
id: docket-ynu
title: "Docket's needs-you list and Approve in Herdr's phone app"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 455."
stage: "end"
---

## For you
From Herdr's phone app you see what needs you in docket and act on it: a small docket terminal program shows the needs-you list (questions, Your steps, pull requests waiting for Approve) and lets you answer, mark a step done, or Approve a pull request at the exact head shown. When anything needs you, that terminal reports "needs you" to Herdr, so it rises to the top of the phone's Inbox beside the agents.

## Why now
Owner, 2026-12-19: "i'd like to get better phone integration w/ the phone app" (Herdr's phone app), and item 4 of the landscape survey (sk-q-cacf382fabb91896). Waiting for the owner's Approve is about 16.5% of build wall time.

## Touches
Spec first. What Herdr's phone app offers (herdr.dev/mobile, read 2026-12-19): an Inbox of every machine's terminals sorted needs you / done / working / idle; typing into real terminals with a key bar and a compose box (paste, dictation); it connects to herdr-core over SSH (Tailscale away from home), no account or relay. Status comes from the Program Status Protocol (OSC 7501, e.g. state=blocked). It documents no push API, notification cards or action buttons, and no desktop app windows, only terminals. So docket's side is a terminal program (a docket inbox TUI run with hc) that emits OSC 7501 and writes answers, step outcomes and Approves through docket as the owner, never a second approval writer.

## Leaves alone
The merge rule (Approve at the current head); the desktop window; Herdr itself.

## How to check
With the phone connected to the desktop over Herdr: a new question makes the docket inbox terminal show "needs you" in the phone's Inbox; opening it lists the question and a waiting pull request with its head; Approve there is recorded for that head and the merge guard accepts it; if the head moved since the list was drawn, Approve is refused and the list refreshes. Answering a question there marks it answered on the desktop.

## Risk or cost
High: approvals from a second device. Mitigated by being the same owner user over the owner's SSH, and by pinning to the head shown. Whether the app notifies in the background is unknown (the page only describes an in-app banner); check on the phone.

## Visual change
No

## Notes
- 2026-12-19 user: 2026-12-19 owner connected Herdr's phone app to the desktop over LAN SSH (port 22, the app's own ed25519 key added to authorized_keys; the app doesn't document its key flow). Still to check on the phone: whether it notifies when closed.
- 2026-12-19 user: Owner answered docket-q-e57cc6a5d76ff1d7 'yes yes': (1) phone writes need an account and environment only the owner can use, unreachable by agents, and stay off on today's shared setup until that separation is proved; (2) pictured design questions show on the phone as 'Review in Docket on desktop' with no pick, still counted as needing you; other question kinds and step outcomes stay answerable on the phone; pull requests still need the window's checks.
- 2026-12-19 user: Phone check (docket-s-e767af7755aced8b, docket-q-9bcd13d612c718bf): no usable result. The step's wording didn't make clear the owner should watch the phone for notices; the phone stayed asleep and no observation was recorded. Treat Herdr's app notifying for a blocked terminal, open or in the background, as unverified; the spec must not rely on it. If it matters, retry later as one plain instruction: 'Lock your phone; within a minute a notice should appear. Did it?'
