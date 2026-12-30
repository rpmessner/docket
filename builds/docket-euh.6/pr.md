## Summary

Another machine's tab gets the same quieter controls as this machine: one worded button and ⋯ together on the right of each card (your pick A).

```text
remote card footer
  Backlog         harbor-4 ............ P2 [Bring back] [⋯ Copy number]
  epic            harbor-3 ............ P2 [Bring back epic] [⋯]
  question        ................ [Accept | Send answer] [⋯]
  step            ................ [Done] [⋯ Done with a result · Cannot do]
  pull, unpaired  "Pair both windows to approve here…" [Pair windows] [⋯ why Approve is unavailable]
  reader          ← Back to list · document → (links, not keys)
  offline         same layout; Bring back and Done dimmed; Copy number and step drafts still work
```

Tickets: docket-euh.6
Design: docket-euh.6 docket-q-9c617aa0e12cb1f0 e24c4159c387c00ede3c2d12931ced6735c7fcf983f354bda0bca46221eb7be8 A: actions on the right
Visual change: docket-euh.6/backlog-actions: Bring back moves inside its card, unfilled; epics say Bring back epic; ⋯ offers Copy number
Visual change: docket-euh.6/question-actions: Accept or Send answer sits beside ⋯, unfilled when it repeats
Visual change: docket-euh.6/step-actions: Done is unfilled when it repeats; Done with a result and Cannot do move into ⋯
Visual change: docket-euh.6/pull-actions: when pairing is needed, Pair windows is the only worded button and ⋯ says why Approve is unavailable
Visual change: docket-euh.6/reader-links: the remote reader's back and document routes are links instead of keys
Visual change: docket-euh.6/offline-actions: cached cards keep their layout and dim Bring back and Done; Copy number and step drafts stay available

## Try it

After install, open another machine's tab and use Backlog and the review queues as usual. Tab from the main button to ⋯, open it with Down and close it with Escape. On Backlog, the P2 and button columns line up even when one row says Bring back epic.

## Evidence

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 ee613484b8fbc416978237a6d0096700e5534801

Both sides come from regular builds in a private Sway session at 1600 × 1000, light theme, with a made-up Boathouse machine and Harbor project and the same stub Herdr and forge.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.6/backlog-actions | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/backlog-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/backlog-actions/build-after.png?raw=true) |
| docket-euh.6/question-actions | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/question-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/question-actions/build-after.png?raw=true) |
| docket-euh.6/step-actions | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/step-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/step-actions/build-after.png?raw=true) |
| docket-euh.6/pull-actions | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/pull-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/pull-actions/build-after.png?raw=true) |
| docket-euh.6/reader-links | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/reader-links/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/reader-links/build-after.png?raw=true) |
| docket-euh.6/offline-actions | ![before](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/offline-actions/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/offline-actions/build-after.png?raw=true) |

Other states, after: the pull refusal menu ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/extras/build-pull-refusal-after.png?raw=true), an offline step draft ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/extras/build-offline-step-typed-after.png?raw=true), offline Copy number ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/extras/build-offline-copy-menu-after.png?raw=true), the reader's document link ![after](https://github.com/rpmessner/docket/blob/6b43cf87c9da96a6a85467855c06ce295ed720bd/docket-euh.6/extras/build-document-after.png?raw=true)

- Rendered tests for the pull note's placement and Backlog's column alignment failed on the old layout and pass now.
- In the private session, Return copied an offline ticket number without opening it; Escape, Down and Return reached a local step draft; the reader opened the document and went back; one click approved a made-up ticket from Backlog and one from Work approvals.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, including the shared-control check.
- Not tried: paired approval against a live second machine (simulated only) and live chat recovery. The standalone Questions view is docket-euh.8, building now.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Only how remote cards lay out their buttons changes; no remote permission or recorded answer changes. docket-euh.8 (standalone Questions), docket-8xg.3 (Triage) and docket-boo.6 (Home) touch nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
