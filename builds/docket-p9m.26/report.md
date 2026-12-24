# docket-p9m.26: Project type control mockups (draft, no Image: lines yet)

**Recommendation: Type button in the project picker (one option, `picker`).** There is no stronger place. The picker already lists every project, including ones with no open pull requests (the gap in the ticket), and it already holds the per-project Park control. A second place (project header or settings page) would add a new surface for a rarely used owner action.

## Option: `picker`
Each project row gets a **type button** (current type + chevron) between the order arrows and Park. The picker widens from 452 to 560 px to fit it.
- Click it: an inline panel opens under the row with the three types as radio choices. Each choice has its plain-words rule:
  - Production: Needs your Approve before it merges.
  - Personal: Merges once the gate and a review pass at the latest head. No Approve needed.
  - Prototyping: Merges once build and tests pass at the latest head. No Approve or review needed.
  - Footer on every list: Protected paths and one-way changes always need your Approve.
- Choosing a type that loosens Production (or leaves an unknown type) opens a confirmation in the same panel: "Change atlas to Personal?", "Agents can then merge atlas pull requests without your Approve. A pull request will need …", Cancel / Change to Personal. Nothing is written until the confirm button. A move back to Production needs no confirmation (not pictured).
- No type: shows "Production"; the panel says "atlas has no type set, so it counts as Production."
- Unknown type: the button reads "Unknown type" in the warning colour; the panel says "ember's type “staging” isn't one docket knows. Until you pick one, pull requests need your Approve." and no radio is selected. Unknown is never a choice.

## Pictures (state folders, each with `before.png` = the picker today, and `picker.png`)
`current-1198-dark`, `current-658-light`: closed list, all four type states on rows (atlas none→Production, ember unknown, harbor Personal, lantern Prototyping).
`choices-1198-dark`, `choices-658-light`: panel open on atlas (no type), showing the three rules.
`confirm-1198-dark`, `confirm-658-light`: confirmation for atlas → Personal.
`unknown-1198-dark`, `unknown-658-light`: panel open on ember (unknown type).
16 pictures, cropped to the picker. The two projects' no-type and unknown cases are in `current`, `choices` and `unknown`.

## Findings
- At 658 the row still fits (name truncates first); the arrows column stays aligned because the type button has a fixed 128 px width.
- Dark uses the owner's Forest Night palette, light uses Catppuccin Latte, both from the theme file; data is made up (atlas, ember, harbor, lantern in a scratch config).
- The confirmation uses the orange "needs you" border and a primary button naming the target type, so the loosening is stated before it applies.
- Open questions for the owner: (1) is a confirmation also wanted for Personal ↔ Prototyping (as drawn, only away from Production/unknown)? (2) The panel pushes later rows down; fine at 4 projects, scrolls with more. (3) Types come from skills `factory.yaml`; the mock lists the three known ones.
- Not pictured: the owner-only command, local override file case, error on write.

## Evidence
Native window captures (`docket ui shot`) in a private headless Sway, scratch config and state dirs, made-up repos under the session scratchpad; the owner's window was never touched. Prototype: throwaway commit `ebf467fd6e74e46ba2d65a7281a61880e65fb934` on `design/docket-p9m.26-project-type` (`crates/docket-window/src/view/picker/typeproto.rs`, mock types from the project name, state from `DOCKET_MOCK_TYPE_UI`); not to be published. No tests or product gate (design round).
Local pictures: `~/dev/utils/docket-worktrees/docket-p9m.26-type-design/.pi/design/docket-p9m.26/`.

## Images
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/current-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/current-1198-dark/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/current-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/current-658-light/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/choices-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/choices-1198-dark/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/choices-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/choices-658-light/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/confirm-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/confirm-1198-dark/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/confirm-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/confirm-658-light/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/unknown-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/unknown-1198-dark/picker.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/unknown-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/764e86a1dbdf285e6a5a6da51c23352c0a607921/docket-p9m.26/unknown-658-light/picker.png?raw=true
