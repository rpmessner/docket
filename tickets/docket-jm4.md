---
id: docket-jm4
title: "my_mac: view and act on the desktop's docket remotely, set up by both machines' coordinators"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-21m","docket-9db","docket-v2q"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "my_mac views and acts on the desktop's docket over its existing Herdr link (no repo copy, no new ssh key; the temporary key was removed). Verified: my_mac's coordinator confirmed hc send to desktop/t1fx and the machine switch with the desktop selected; the owner answered two throwaway questions from my_mac (docket-q-380ca55cfa154c41 accept, docket-q-5ea40f0867072665 'same') and they landed on the desktop; the owner reports the same Board counts and badges on both. The Undo leaves no history entry when pressed before commit, so it is owner-reported only. Focus on my_mac's desktop footer comes with docket-v2q.4 and dot-iiz; far approval with docket-vbl."
---

## For you
Sitting at my_mac, you open the docket window, pick this desktop in the machine switch, and see the desktop's projects, builds, questions, steps, approvals and pull requests looking the same as they do on the desktop itself, and you can act on them (answer, approve, Go) with the action recorded on the desktop. The coordinators on both machines work this out between them instead of handing you setup steps.

## Why now
Owner, 2026-12-17, from my_mac: he wants to follow and act on the desktop's work from there. Until now the remote work (docket-4bo, docket-v2q) has only been tried in the other direction: the desktop viewing work_mac. my_mac is the first case where the desktop is the far machine.

## Touches
- my_mac: Herdr and docket (window and CLI) installed; a Herdr machine entry for the desktop; docket config. Unlike work_mac, this is the owner's personal Mac; the work_mac rules (docket-e7x, no agent changes there) are not assumed to apply, and the coordinator confirms with the owner before changing anything on it.
- Desktop: whatever it needs to be reached as the far machine: ssh access for my_mac's key, Herdr's far side, the docket CLI on PATH for non-login shells.
- Coordination: which coordinator owns which step on each machine, how they reach each other (hc send needs a machine entry on both sides; work_mac had none for the desktop, per docket-e7x notes), and where the setup is recorded. Follows the routine from docket-9db (PR 289) where it applies.
- Parity: the far view itself is docket-21m (Remote window follow-ups, docket-v2q). Any differences found from my_mac go there as tickets, not into this one.

## Leaves alone
work_mac and its setup. The one-machine-per-repo rule: the desktop stays the machine that runs docket, dotfiles and skills; my_mac only views and acts through the far connection, it does not get its own coordinators or copies of those repos for approvals.

## How to check
From my_mac: the machine switch lists the desktop as connected; the desktop's docket project shows the same Board counts, Questions, Your steps and Pull requests as the desktop window at the same moment; answering a disposable test question from my_mac changes it on the desktop (docket question show there), and Undo works.

## Risk or cost
Approving from my_mac acts on the desktop's real records; test only with disposable tickets. Opening ssh into the desktop from another machine is a security change; key-only, LAN-only. On 2026-12-17 the desktop could not reach my_mac at its configured address (192.168.50.38, no route to host), so the address or network may have changed.

## Visual change
No

## Notes
- 2026-12-17 user: [instruction 6c02d82f98a0] Owner is at my_mac now (2026-12-17) and wants this working, coordinated across the named coordinators on both machines (docket t1fx, skills t75, dotfiles t16s here; whatever runs on my_mac). Target: docket-jm4. Change: treat it as cross-machine setup led by you, not a plain worktree build: work out who does each step, bring in skills/dotfiles coordinators for their parts (Herdr machine entry, ssh, install tasks), and ask him only for what needs his hands on my_mac. Constraints: this PC can't reach my_mac at 192.168.50.38 right now (no route to host from here at 06:05Z), and Herdr here knows only work_mac; confirm with him before changing anything on my_mac; desktop stays the machine that runs docket/skills/dotfiles; test approvals only on disposable tickets.
- 2026-12-17 user: 2026-12-17 plan (t1fx leads): desktop is 192.168.50.240, sshd active, linger on, hc/herdr-app/docket found by non-login zsh; desktop cannot reach my_mac (192.168.50.38 incomplete ARP), so my_mac dials in: (1) owner says what is on my_mac (docket-q-40ff6947abb23c7d); (2) an agent on my_mac, with the owner's OK, makes an ssh key and I add only its public key to the desktop's authorized_keys (key-only and LAN-only sshd/ufw settings need sudo: dotfiles t16s or an owner step); (3) my_mac runs hc machine add for the desktop; (4) docket on my_mac lists the desktop; (5) disposable-ticket test of answer and Undo from my_mac.
- 2026-12-17 user: [instruction aa7d96f6eadc] Follow-up to 6c02d82f98a0. Owner (owner-chat, 2026-12-17): "well it has a docket coordinator right now, but only to handle the adoption". So my_mac already runs a docket coordinator, scoped to adopting docket there. Use it as the my_mac-side counterpart for jm4's steps on that machine (reach it once a Herdr machine entry exists in either direction, or through the owner meanwhile). Constraint: it stays an adoption coordinator. It does not take over coordinating docket, skills or dotfiles tickets, and does not approve, build or merge the desktop's tickets; jm4's 'my_mac gets no coordinators of its own' line means no second coordinator for those repos' records, not that this adoption session must go.
- 2026-12-17 user: [instruction b318ce027de0] Follow-up to aa7d96f6eadc. Owner (owner-chat, 2026-12-17): "we don't have to adopt docket into docket if htat makes sense". Scope: my_mac's adoption does not set up the docket repo as a tracked project there (no docket.toml/tickets adoption of a docket checkout on my_mac, no coordinator for it). my_mac sees the docket repo's records only through the far connection to the desktop, which runs it. Pass this to the my_mac adoption coordinator so it drops any docket-repo adoption step.
- 2026-12-17 user: 2026-12-17: added my_mac's link key (SHA256:Vz/vS3q+u8bWStcEdc4CGHkQo0OOUu7DKa5hBE0L9Ho, comment my_mac-to-desktop) to the desktop's authorized_keys, limited from=192.168.50.0/24, no agent or X11 forwarding.
- 2026-12-17 user: 2026-12-17: my_mac already has a connected Herdr machine entry 'desktop' (through its existing ssh setup); the new desktop_link key was not needed, so I removed it from the desktop's authorized_keys again. No removal of the existing entry. Next: my_mac's coordinator confirms the link with hc send desktop/t1fx; then the disposable-question test.
- 2026-12-17 user: 2026-12-17: my_mac's coordinator (macbookpro/t1) confirmed over the existing Herdr link: hc send to desktop/t1fx works, and my_mac's Docket window lists and has selected the desktop. The unneeded link key was deleted on my_mac.
