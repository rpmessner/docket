---
id: docket-c9s.2
title: "Window offers Resume when a coordinator's terminal came back as a bare shell"
type: bug
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-21
close_reason: "Merged as pull request 495 (9b282791): the footer shows Coordinator: stopped with a Resume popover. Captures matched the approved pictures; gate passed at 2279da8d. It reaches the installed window with the next install, after docket-e7x.3 brings the rest of the work onto main."
stage: "end"
---

## For you
After a reboot, the footer gives you a Resume button for any coordinator whose terminal came back as a plain shell, instead of a state with no way to bring it back.

## Why now
After the 2026-12-20 reboot, Herdr reopened the kept coordinator terminals as bare zsh shells that still carry role=coordinator and their session label (docket, skills, dotfiles, foreman and global). docket reported them as 'The coordinator cannot receive notices' (global: conflict), and link.rs turned a labelled agentless shell into Candidates → Choose (global: Trouble). Neither state offers Start or Resume, so you had no button. coordinator-start already handles this: existing() lists such shells as stale, and retire() closes them and resumes the labelled session. docket-chat ran coordinator-start --pair by hand. Reported by docket-chat.

## Touches
The coordinator state the window derives (link.rs), and the footer's coordinator row for docket and global.

## Leaves alone
coordinator-start's behavior, and how terminals are labelled.

## How to check
With the only labelled terminal for a role being a live shell with no agent (the launcher's agent_running rule), the footer shows Resume, and pressing it runs the same path as coordinator-start. A live agent still reads Live; two live agents still read conflict; no labelled terminal still offers Start. Test with fake Herdr listings for each case.

## Risk or cost
Small; a coordinator footer state. It's a visible change, so you pick from pictures first.

## Visual change
Yes
