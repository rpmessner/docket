## Summary

Tickets: docket-4kb.16

Design: docket-4kb.16 docket-q-5c36828f27de84bd 139b6fb3bd6dd423c28a3e90ee8b7403d95321b55f92a502734863df49237957 Regrouped

Visual change: docket-4kb.16/question-658: narrow window, Questions: a choice card with the recommended option outlined and labelled, and a write-in card; Send answer on the left, Ask for more evidence and Not now together on the right.

Visual change: docket-4kb.16/question-1198: the same in the wide split.

Visual change: docket-4kb.16/design-review-658: narrow window, a design question: Before and each option in its own column, a Pick button under each option, the recommended Pick filled.

Visual change: docket-4kb.16/design-review-1198: the same in the wide split, two options at a time with a pager; Before stays in view.

Question cards are your pick, "Regrouped".

```diff
 question card (choice, several, confirm, write-in)
-  the recommendation as a separate line of text above the options
+  the recommended option is outlined and labelled "Recommended" in the list (it is not selected for you)
+  a recommendation that matches no option keeps its own line, with the same label
-  Send answer, Ask for more evidence, Not now as three loose buttons
+  Send answer on the left; the two quieter actions share one rail on the right
 design question
+  each option's Pick sits under its own pictures; the recommended Pick is filled
+  when options do not fit, a named pager ("Options 1–2 of 3") moves them; Before stays
 Answered
+  your answer and the suggestion are separate blocks, so it is clear which was which
```

What a question records, and who may answer, are unchanged.

## Try it

After this is installed: Decisions → Questions. On a choice question the recommended option is outlined; on a design question each Pick is under its pictures. Open Answered: your answer is in its own block.

## Evidence

Captured: 758421511cfea3d3dd696118acd99117c276d9b7 6461a0b5db95adc6c1a07ed91431640e8798ef4d

Offscreen renders of the whole window with made-up questions (photo albums, a weather chart).

| Change | Before | After |
| --- | --- | --- |
| docket-4kb.16/question-658 | ![before](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-658/built-after.png?raw=true) |
| docket-4kb.16/question-1198 | ![before](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-1198/built-after.png?raw=true) |
| docket-4kb.16/design-review-658 | ![before](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/design-review-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/design-review-658/built-after.png?raw=true) |
| docket-4kb.16/design-review-1198 | ![before](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/design-review-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/design-review-1198/built-after.png?raw=true) |

An answered question after the change: narrow ![answered](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-658/built-after-answered.png?raw=true) wide ![answered](https://github.com/rpmessner/docket/blob/4e34de26e355e05bd23fc2cb2c4c53fb2bc41817/docket-4kb.16/question-1198/built-after-answered.png?raw=true)

- Tests: the recommended row is marked and not selected; Tab goes editor, Send answer, Ask for more evidence, Not now; the pager keeps Before and never splits an option from its Pick; long option text wraps without moving the buttons.
- `scripts/gate.sh` exited 0.

**Different from the picture you picked:** the window's panels and the merges since the mockup shift margins and line breaks. A second card's draft text is not shown (offscreen captures omit drafts).

**Not verified:** not tried in your real window or against a question from another machine.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every question card, which is how you answer everything. The answer handlers are unchanged and covered by the existing input tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
