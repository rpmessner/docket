---
id: docket-v2q.4
title: "Far read says Herdr is offline when hc isn't on a non-login PATH, hiding Focus and Start"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: ["docket-jm4","docket-lqi.10"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 306."
---

## For you
On my_mac, looking at the desktop's projects, the far tab sees the desktop's Herdr as running and shows the same coordinator buttons as the desktop's own window: Focus when the coordinator is running, Start when it isn't, Resume or Start a new one when it ended. Today it says Herdr is offline and shows no buttons, although Herdr is running on the desktop. Found by the owner on my_mac on 2026-12-17: "i dont' seem to see the buttons to launch/focus coordinators on the osx version" and "it says herdr offline, but its not i'm using it here".

Reproduced on the desktop on 2026-12-17 with the installed docket, `docket coordinator --json` in a minimal environment:
- `PATH=/usr/bin:/bin`: every repo reads `"source":"unreachable","reason":"Herdr is unavailable"` and global reads `offline`, while Herdr is live.
- The same plus `~/.local/bin` on PATH: correct addresses (t1fx, t16s, t1dx). `XDG_RUNTIME_DIR` alone makes no difference.
So docket finds Herdr only by looking up `hc` on PATH, and `hc` lives in `~/.local/bin` (a symlink to herdr-core). When my_mac's Herdr runs the far docket on the desktop over ssh, the shell is non-login and non-interactive, so `~/.local/bin` is probably not on PATH and the far read reports Herdr offline. The far footer (`machines/view/coordinators.rs`, `Controls::actions`) shows no button for `Presence::Offline`, which hides Focus and Start.

The same class of bug was fixed for git and gh when docket starts from the Dock (docket-lqi.10, PR 288).

## How to check
- On the desktop, `env -i HOME=$HOME PATH=/usr/bin:/bin docket coordinator --json` reports the live coordinators, not "Herdr is unavailable".
- A test in the far read with no `hc` on PATH still finds Herdr's command where Herdr installs it, and reports a clear "hc not found at …" when it truly isn't installed. That case must not read as Herdr being offline.
- On my_mac, the desktop's docket footer shows Focus, and pressing it focuses the desktop coordinator's terminal.

## Visual change
Specified
> i dont' seem to see the buttons to launch/focus coordinators on the osx version

## Notes
- 2026-12-17 user: [instruction f5c11444fc4d] Owner accepted docket-q-614062b06d4e4dab (2026-12-17): stopgap for v2q.4. Target: dotfiles coordinator (t16s). Change: ask it to add ~/.local/bin to PATH in ~/.zshenv (tracked in dotfiles; read by every zsh, including the non-login ssh commands my_mac's Herdr uses to run docket on the desktop), idempotent and without duplicating the .zshrc entry. Verify afterwards on the desktop: ssh-style 'zsh -c "docket coordinator --json"' from a non-login shell reports live coordinators, and the owner sees Focus on my_mac's desktop footer. docket-v2q.4 (docket finding hc without PATH) still goes ahead; this does not close it.
- 2026-12-17 user: 2026-12-17: dotfiles stopgap dot-iiz merged (dotfiles PR 103, ee179b1) and live on the desktop; the Mac's dotfiles checkout tracks another remote, so the owner brings it over there (owner step on dot-iiz). This ticket's fix (docket finds hc without PATH) still publishes.
- 2026-12-17 user: 2026-12-17 dotfiles stopgap dot-iiz closed (Mac fork efaa966): a bare non-interactive zsh finds ~/.local/bin/hc and docket coordinator --json works on the Mac. docket's own fix merged as pull request 306.
