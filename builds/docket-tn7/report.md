# docket-tn7 · Chat about this

**Recommend inline.** The label tells you what will happen before you press it. On the narrow split reader, Live fits beside Not decided without adding a row. On Your steps the header chip pushes the instruction and follow-up onto extra lines. The menu saves action-row space but costs a click and uses the same icon as Questions. A third placement would separate the action from its ticket without solving a different problem.

Mockups only. Throwaway commit `1866faaaed74508808b77b162902690255045721` on `design/docket-tn7-chat`. Do not merge. Folder: `~/dev/utils/docket-tn7-round/.pi/design/docket-tn7/`.

## Options and changes

Both options cover every change below. **inline** places Chat about this alongside the item's existing actions, then Open chat with Live or Idle. **menu** places a button in the header, opening a one-item menu; an existing chat shows a labelled chip. Both routes would focus an existing chat. Blue indicates an action, amber starting, green live, teal idle and red failure. No partial-success state is proposed.

Evidence order: today where included, inline, menu. Per message-r1, the two reader baselines are the only today images; no repeated baselines for unchanged tabs or nonexistent chat states. All 16 are whole windows, not sheets.

### reader-658 · No chat yet. Footer action vs expanded header menu.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-658/today-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-658/inline-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-658/menu-658.png?raw=true

### reader-1198 · Live chat in the split reader. Full ticket number and long title remain visible.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-1198/today-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-1198/inline-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/reader-1198/menu-1198.png?raw=true

### question-1198 · Questions. Beside Accept vs beside Needs you.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/question-1198/inline-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/question-1198/menu-1198.png?raw=true

### step-1198 · Your steps. Idle chat beside Cannot do vs beside the ticket link.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/step-1198/inline-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/step-1198/menu-1198.png?raw=true

### pull-1198 · Pull requests. Before Send back vs in the project header.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/pull-1198/inline-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/pull-1198/menu-1198.png?raw=true

### starting-658 · Discussing a ticket with a footer error. Starting chat… uses the shared busy button. The approval error stays visible.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/starting-658/inline-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/starting-658/menu-658.png?raw=true

### failed-658 · Herdr offline. Footer explains recovery; Retry chat stays at the original action.
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/failed-658/inline-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5606bdc176f27dfdabebfda5e32d9318a777e07/docket-tn7/failed-658/menu-658.png?raw=true

## Verification and review

- `CHAT_SHOTS=$PWD/.pi/design/check CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --lib --locked --offline chat_round -- --ignored`: 1 passed, 0 failed, 621 filtered out. `Request::Shot` at 1× with `capture_motion` set and cleared. Fake Herdr only. No desktop windows or child terminals started.
- Inspected all 16 final PNGs at full size. No overlapping controls, cut glyphs or clipped actions. Six epics, 30 child tickets, two long epic names, `docket-dnc.37.17`, 160-character title. Windows 900–1200 px tall. All 16 local files matched the coordinator's pinned Git blobs byte for byte.
- `git diff --check` clean against `baa7f164d3aaef690202f47cb241ff36400f7bc7`. Main checkout `docket check`: valid, no errors; unrelated warnings for docket-4bo and claimed tickets with nothing running.
- **Standards:** no critical or important findings. Static test data, no new event handling. Minor: `input_tests/chat.rs` repeats the page-to-status lookup in `header` and `inline`; discard both with the prototype.
- **Spec:** fixed missing real tab context, sparse board, oversized windows and a split-reader heading cut by the viewport. No remaining mockup gaps. **Risk:** no wire, persistence, shared config, public API or live process changes. No product gate or launcher checks in this round.
- **Visual review:** hierarchy, typography, colour and status visibility read clearly. Composition/density: the menu adds wrapping on Questions and Your steps. Affordance/recognition (minor): the header icon alone is ambiguous; prefer inline or provide a labelled tooltip on focus and hover. Fitts’s law: 32 px controls stay next to the item, not in a global toolbar. Brand lens skipped: no mood, voice or tokens document. Keyboard, focus, timing and actual retry behaviour are unverified by static images.

## Skills ticket input and remaining work

After the owner picks a placement, the skills repo needs a dedicated issue-chat role and terminal labels (`role=issue-chat`, `ticket=<id>`), distinct from owner chat and coordinator. The launcher needs the correct repo, space and machine, the reviewed remote route after docket-qe3, and a first brief limited to this ticket, notes, linked questions, steps, pulls and build documents. Require one chat per repo/ticket: focus rather than duplicate, including repeated presses. Define permitted writes and ownership boundaries explicitly (ticket notes/questions and owner-quoted follow-ups need a decision); no launches, build steering, interruptions, holds or coordinator writes. Define retirement on ticket close. Keep ticket state in docket, not Herdr. None of this was implemented or exercised here.
