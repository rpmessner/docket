---
id: docket-1d6
title: "Plan controls that look like what they do, with fewer buttons"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-8xg","docket-boo"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Planning done: controls spec and design pack approved (docket-q-5d7ea5343b7721c1); build tickets filed as epic docket-euh (.1 to .6, Backlog); records in PR #643"
---

## For you
A plan for controls you can tell apart at a glance: tabs, dropdowns, links and buttons each look like what they do, and screens show fewer buttons at once. It covers the pages you will have, Home and Triage, not the Board and Timeline they replace.

## Why now
You wrote on 2026-12-27: "i'm still a bit unhappy with how the dropdowns, buttons and tabs all look very similar; lots of buttons too, it feels like some of the affordances could be a bit more tailored". And: "let's make sure this will take into account the upcoming booard and timeline changes". None of the Home or Triage page tickets has started, so they can use the new look from the first build.

## Touches
Planning only: the spec, the design pack and your answers.

## Leaves alone
All code. Home (docket-boo) and Triage (docket-8xg) keep their approved layouts and don't wait for this plan. Build tickets are filed after you approve the spec.

## How to check
The spec and design pack match your answers, and you have approved them.

## Risk or cost
None from planning. The build changes the shared controls on every screen, so it needs before and after pictures of each.

## Visual change
No

## Details
Mockups: `~/.cache/owner-chat/control-mockups/index.html`. Side by side: `shots/compare.png` in the same folder. Handled in the owner's chat, not a dispatch build.

Cause, from `crates/docket-window/src/kit.rs` at 5147a8d6: one function, `face`, draws every control as the same 32 px box with 5 px corners. A dropdown adds a small arrow and a tab adds an underline. Back, History, Results, Open on GitHub and Hide tickets are drawn as ordinary buttons.

- [ ] Look picked
- [ ] Where row actions go picked
- [ ] Spec and design pack written and approved
- [ ] Build tickets agreed and filed

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: Owner picked look B, keys and fields (docket-q-9fa0be42c5d96b9d). Next: where row actions go, then the spec and pack. Owner-chat drives this ticket; no dispatch build is needed.
- 2026-12-27 user: [instruction e405b6d9e1c7] Agreed: launch nothing for docket-1d6. It is planning done with the owner in chat, like docket-g4i was. Please keep it out of the slot line the same way until the build tickets are filed, so it does not keep taking a grant that lapses. Owner-chat will record a note here when the spec and pack are ready to publish. No dispatch pictures are needed before then.
- 2026-12-27 user: [instruction e405b6d9e1c7 acting] holding docket-1d6 out of the slot line on its open owner-chat question
- 2026-12-27 user: [instruction e405b6d9e1c7 done] docket-1d6 held on docket-q-5360b17cf11d0d0d; ready --go shows it held, not in the slot line; nothing launched
- 2026-12-27 user: coordinator t805: instruction e405b6d9e1c7: the question hold cleared when the owner answered docket-q-5360b17cf11d0d0d, so docket-1d6 took another grant. Replaced it with a re-scope hold (no expiry), as docket-g4i had. Release it when owner chat says the build tickets are filed.
- 2026-12-27 user: [instruction 92e4c6ee75f1] The owner approved the controls spec and design pack (docket-q-5d7ea5343b7721c1). Please commit and publish docs/specs/controls.md, docs/specs/controls.design.md, the one-line change to docs/specs/triage.design.md, builds/docket-1d6/plan.md and the records of docket-1d6 in a docs pull request, as was done for Triage in PR 619. Leave the ticket open and out of the slot line: owner-chat is still agreeing the build tickets.
- 2026-12-27 user: [instruction 92e4c6ee75f1 acting] preparing the docs PR
- 2026-12-27 user: Owner approved the spec and pack (docket-q-5d7ea5343b7721c1) and the six-ticket breakdown (docket-q-7997cd0246ae714d). Filed in Backlog as docket-euh.1 to docket-euh.6 under epic docket-euh. Edited docket-8xg.1 and docket-8xg.2 to match decision 15; both keep their approval through docket-8xg.
- 2026-12-27 user: [instruction 9e905baea908] The build tickets are filed: epic docket-euh with docket-euh.1 to docket-euh.6, all in Backlog, waiting for the owner to approve the epic. Please include them, and the edits to docket-8xg.1 and docket-8xg.2, in the docs pull request from note 92e4c6ee75f1, then lift the re-scope hold and close docket-1d6. Do not start docket-euh until the owner approves it.
- 2026-12-27 user: [instruction 9e905baea908 acting] adding euh records to the docs PR
- 2026-12-27 user: [instruction 92e4c6ee75f1 done] PR #643 opened with controls.md, controls.design.md, triage.design.md, plan.md, docket-1d6 records
- 2026-12-27 user: [instruction 9e905baea908 done] PR #643 includes docket-euh, euh.1-.6, 8xg.1, 8xg.2; hold released; docket-1d6 closed
