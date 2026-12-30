---
id: docket-boo.15
title: "stalled: a self-build's coordinator switch is ignored"
type: bug
status: closed
priority: 2
parent: docket-boo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-28
closed: 2026-12-28
close_reason: "Not wanted: it fixes how docket reads the workflow scripts' loop records, which are being deleted (owner, instruction 80d2e098ff7d)."
---

## For you

`docket stalled` stops saying "Nothing is working on this" about a self-build whose coordinator restarted and took it back.

## Why now

Reported by another machine's dotfiles coordinator on 2026-12-28. After a coordinator restart, `loop_record.py update --coordinator` appends `- Switch coordinator: <new>` to loop.md. For a `--self` build, `LoopRecord::self_build_coordinator` (crates/docket-core/src/doc/loop_record.rs) still returns the original `Coordinator:` line, and herdr.rs doesn't fall back to `takeover_coordinator` once that value exists. So `docket stalled` reports the build as abandoned even after `docket slot self`.

## Touches

`self_build_coordinator` in loop_record.rs, which should prefer the last `Switch coordinator` line, and its tests.

## Leaves alone

Non-self builds and how takeover works for them.

## How to check

A loop.md with a `Coordinator:` line followed by a `- Switch coordinator: tNEW` line resolves to tNEW, and `docket stalled` shows the live coordinator for that build. A test covers both a self-build with no switch and one with a switch.

## Risk or cost

Small: one read path.

## Visual change

No

## Details

Self-builds are being retired along with the workflow scripts, so this matters only until that lands.

## Notes
- 2026-12-28 docket: Backlog: Deferred by request
- 2026-12-28 user: [instruction 80d2e098ff7d] From owner-chat, 2026-12-28. The owner said, verbatim: 'this new docket ticket goes against what we  are doing in docket, can we get rid of it'. They didn't name the ticket; I read it as this one, because it is the newest unapproved one and it repairs loop_record.py and self-build handling that is being deleted with the workflow scripts. Close docket-boo.15 as not wanted, with that reason, and don't build it. From here on, don't file docket tickets that only fix how docket reads the workflow scripts' files. docket-p9m.27 is not covered by this: the owner approved it and it is what lets merges work without closeout.py.
- 2026-12-28 user: [instruction 80d2e098ff7d acting] closing boo.15 as not wanted
- 2026-12-28 user: [instruction 80d2e098ff7d done] docket-boo.15 closed as not wanted; no build
