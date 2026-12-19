## Summary

Tickets: docket-4kb.13

Design: docket-4kb.13 docket-q-f28e13346aaa8254 8ffd3232a79515decd838a1468ed67e724412c303632a0aaad9e394579fedcbe Progress

Visual change: docket-4kb.13/pull-states-658: narrow window: the same pull request card in five states (checking, ready, saving, approved, blocked by a conflict); Send back and Approve are in the same place in every one.

Visual change: docket-4kb.13/pull-states-1198: the same in the wide split.

On a pull request card, Send back and Approve keep their place while docket is busy, and the button itself says what is happening. You said: "the approval buttons shouldn't disappear in favor of text that represents loading states, the loading states should be integrated into the button design"; this builds your pick, "Progress".

```diff
 pull request card, action row
-  while checking pictures or saving: the buttons are replaced by a line of text
+  both buttons always present, same position in every state
+  a busy button changes its words (Checking…, Loading…, Saving…, Sending…) and a line moves along its bottom edge
+  a busy or unavailable button takes neither a click nor Enter
+  the reason sits on one reserved line under the row, so nothing jumps when it appears
 control kit
+  primary and secondary buttons have a busy state (still line under reduced motion)
```

When approving is allowed, and what an approval records, are unchanged.

## Try it

After this is installed: Decisions → Pull requests, on a design pull request while its pictures are being checked. Approve reads "Checking…" with a moving edge and sits where it will be when ready; press Approve and it reads "Saving…" in place.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e 820777e1c94b948be9ca980cab8472e631edafb9

Offscreen renders of the whole window with one made-up pull request shown in five states. A still picture cannot show the moving edge; a test advances the clock and checks it.

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.13/pull-states-658 | ![before](https://github.com/rpmessner/docket/blob/0aa6b30673358268995e517576e072e938fcaba2/docket-4kb.13/pull-states-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0aa6b30673358268995e517576e072e938fcaba2/docket-4kb.13/pull-states-658/built-after.png?raw=true) |
| docket-4kb.13/pull-states-1198 | ![before](https://github.com/rpmessner/docket/blob/0aa6b30673358268995e517576e072e938fcaba2/docket-4kb.13/pull-states-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0aa6b30673358268995e517576e072e938fcaba2/docket-4kb.13/pull-states-1198/built-after.png?raw=true) |

- Tests: twenty local cases at 658, 1198 and the narrowest split with a 160-character title: the two buttons have the same bounds in every state; checking → ready → saving → approved keeps the row at the same height on screen; a busy or disabled Approve refuses click and Enter and records nothing; the edge moves and stays still under reduced motion.
- `scripts/gate.sh` exited 0 (513 window tests).

**Different from the picture you picked:**
- The busy labels are "Checking…" and "Saving…". The picture's "Checking design…" and "Saving approval…" did not fit the button and were themselves cut off; the full sentence is on the line underneath.
- The window's panels, merged since the mockup, frame everything.

**Not converted:** the card for a pull request on another machine keeps its present wording (Sent, Sent, not confirmed, Send again); recorded on docket-vbl. A first read with no pull request yet still shows "Refreshing…" with no card.

**Not verified:** not tried in your real window or against a real pull request.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The Approve and Send back buttons. The same handlers are attached only when the action is available, and tests prove a busy or disabled button records nothing. Three navigation tests that clicked the middle of a card now click its title, because the middle can be a disabled button.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
