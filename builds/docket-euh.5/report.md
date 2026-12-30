# Ticket approval design round

[Compare the two options](design.md). Start with the **Undecided** and **Missing answer** pictures. I recommend B: the approval button and its refusal reason sit with the approval status, while ⋯ stays on the right. A keeps the actions together on the right.

The comparison links 24 native 1600 × 1000 light-theme PNGs. The baseline is `origin/main` at `22a8f946`; both options use a normal dev build of the throwaway prototype at `e8696e4c`. Captures used only synthetic tickets, private Sway, and stub Herdr and forge endpoints. The private session is closed.

Both options saved approval with one click, dismissed and reopened ⋯ by keyboard, and removed approval by keyboard. Both reached the existing Pause form and Backlog prompt. `cargo fmt --all --check` and `docket check` passed; docket reported existing ticket warnings.

This is for a design pick, not for merge. Do first has not landed on main. `design.md` records the remaining keyboard and remote checks and the unchanged worded Chat button.
