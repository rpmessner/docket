## Summary

Tickets: docket-4kb.1

Design: docket-4kb.1 docket-q-5461dd04c82bdfda 7f1e969e40082e397d3c8f17211d1d1e70176642101f10359c890065ee9f4b31 Rail

Visual change: docket-4kb.1/kit: the kit sheet: nine kinds of control in rest, hover, on, disabled and keyboard-focus states.

Visual change: docket-4kb.1/list-658: narrow List: Status and Sort by are joined segments; status filters carry a coloured dot.

Visual change: docket-4kb.1/list-1198: the same in the wide split.

Visual change: docket-4kb.1/step-658: narrow step cards: both kinds have Done, Add result, Cannot do in that order on the left, a solid Done, and "Agent's next step:".

Visual change: docket-4kb.1/step-1198: the same in the wide split.

Visual change: docket-4kb.1/pull-658: narrow pull request: a solid Approve, and Close as a square icon button with a tooltip.

Visual change: docket-4kb.1/pull-1198: the same in the wide split.

The first part of the Rail control kit you picked: one shared set of controls, applied to the List's filter row, both kinds of step card and the pull request card. You said: "see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls".

```diff
+ one module (kit.rs): icon button, primary, secondary, status toggle, segmented choice, menu trigger, disclosure, checkbox, link
 List
-  separate pills for each status and each sort
+  two joined segments; a status shows a coloured dot (red Blocked, green Ready, amber Building); Enter on a segment switches it
 step cards
-  plain steps: buttons on the right, "Add result, Cannot do, Done", "Agent's next step:"
-  steps with actions: buttons on the left, "Done, Add result, Cannot do", "Agent next:"
+  both: on the left, Done (solid), Add result, Cannot do; "Agent's next step:"
 pull request card
+  solid Approve; Close is a square icon with the tooltip "Close"
+  a long pull request title wraps when opened and shows two lines when collapsed
```

Actions that change records keep their words. Every icon-only control has a tooltip and the same name for keyboard and screen readers.

## Try it

After this is installed: Tickets → List: Status and Sort by are joined groups. Decisions → Your steps: every step has Done first, on the left.

## Evidence

Captured: 54801811124c59f3cb0c927a8e9f59c67fc37d3b 507e937994165ad68fde69b6d417a0d015f9df6e

Offscreen renders of the whole window with made-up tickets, steps and a made-up pull request. The kit "before" is a sheet of the old styles at rest, not a screen that existed.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.1/kit | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/kit/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/kit/built-after.png?raw=true) |
| docket-4kb.1/list-658 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/list-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/list-658/built-after.png?raw=true) |
| docket-4kb.1/list-1198 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/list-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/list-1198/built-after.png?raw=true) |
| docket-4kb.1/step-658 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/step-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/step-658/built-after.png?raw=true) |
| docket-4kb.1/step-1198 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/step-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/step-1198/built-after.png?raw=true) |
| docket-4kb.1/pull-658 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/pull-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/pull-658/built-after.png?raw=true) |
| docket-4kb.1/pull-1198 | ![before](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/pull-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a2ed0fee4228f6edd252adc53e8e34cac3b99b76/docket-4kb.1/pull-1198/built-after.png?raw=true) |

- The after pictures for kit, list-658, step-658 and pull-658 are identical to the pictures you picked.
- Tests: each control's states and keyboard activation; the step cards' order and wording; the List filters still filter and sort; a 160-character pull request title stays inside the window (it measured 991 px wide in a 658 px window before).
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** in the three wide pictures the "Show decisions" and "Focus tickets" controls keep their words, where the mockup drew a chevron. That control is its own ticket (docket-4kb.2) and is not converted here.

**Not converted yet** (follow-up tickets, from the inventory): the Graph's controls, the hide-Decisions toggle, the Board, Work approvals, readers and viewers, the copy-number control on Board, Backlog and Work approvals.

**Not verified:** not tried in your real window.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Buttons on the List, step cards and pull request cards. Pressing Enter on a focused List segment now switches the segment instead of opening the first ticket.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
