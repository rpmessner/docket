# Remote controls design round

[Compare the two options](design.md). Start with Backlog and Your steps. I recommend **A**: it keeps the actions in one column and shows more Backlog at a glance. B keeps actions closer to the words, but its open step menu covers the instruction.

The comparison has 18 native 1600 × 1000 light-theme PNGs and five greyscale samples. The baseline is `f86818db`; the two options are on `proto/docket-euh.6-design` at `5c2a0068`. The private Sway session is closed. Nothing was pushed or changed on main.

Both options showed cached cards after disconnecting. In both, Escape closed the step menu, Down reopened it, Return opened the result draft, and Copy number copied `harbor-3` without opening the ticket. In B, the document link opened the fixture document and the back link returned to the ticket. B's unpaired pull menu showed the reason Approve was refused. `cargo fmt --all --check`, `git diff --check`, and `docket check` passed; docket reported existing warnings.

This round needs an owner pick, not a merge. The full mouse and keyboard inventory, live paired actions, independent greyscale check, and normal-day trial are still open. Home and Triage were not on the baseline. The checklist in `design.md` separates what the pictures show from what the build still needs to prove.
