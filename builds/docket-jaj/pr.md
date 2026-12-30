## Summary

You can now run a project's coordinator in Antigravity (agy). Model defaults → Coordinators lists models under **Claude Code** and **Antigravity (agy)** headings, the option you picked (B). Docket starts, resumes and focuses an agy project coordinator itself, with the same guards as Claude Code. Claude Code stays the default, and global and initiative coordinators stay on Claude Code. If agy's guard hooks are missing, docket refuses to start it, keeps your choice, and says how to fix it on a line above the footer. It never switches to Claude Code silently.

```text
Start repo coordinator + chat / Resume coordinator / Focus
  saved coordinator model
    Claude Code → existing launcher (unchanged)
    agy         → herdr/agy_coordinator.rs
                    guard ready?  no  → refuse; "Antigravity coordinator didn't start: guard hooks are missing. Run task dot:symlink in dotfiles, then retry."
                                  yes → start or resume agy in Herdr, same conversation on resume
```

Tickets: docket-jaj
Design: docket-jaj docket-q-d84a42261714df73 b608cf7f1d04857f424c079e7010aceb6ba2bbb6099683a91c1a2f3265215db5 B: list grouped by tool
Visual change: docket-jaj/picker: the Coordinators list grouped under Claude Code and Antigravity (agy), at 972 x 595
Visual change: docket-jaj/picker-wide: the same list at 1642 x 685

## Try it

1. Open Projects → Model defaults → Coordinators, choose a model under **Antigravity (agy)**, and save.
2. Open a project without a coordinator and click **Start repo coordinator + chat**: a `coordinator` tab opens in Herdr running agy.
3. Close that tab and click **Resume coordinator**: the same conversation comes back.

A coordinator that's already running isn't replaced when you change the default. Try the guard probes only in a scratch checkout.

## Evidence

Captured: 5847a00334fe5c8c35c8f98eee8bfcb1a44d0861 4b5a80319866296f9400b30efcec5f37f1ff0d56

Made-up `orchard` project and model list, normal desktop build, the same data both times.

| Change | Before | After |
| --- | --- | --- |
| docket-jaj/picker | ![before](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/picker/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/picker/build-after.png?raw=true) |
| docket-jaj/picker-wide | ![before](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/picker-wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/picker-wide/build-after.png?raw=true) |

The footer when the agy guard is missing (the fixture saves agy and removes one hook link). The controls row matches the before picture pixel for pixel. At 972 × 595: before ![before](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/guard-error/build-before.png?raw=true) and after ![after](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/guard-error/build-after.png?raw=true). At 1642 × 685: before ![before](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/guard-error-wide/build-before.png?raw=true) and after ![after](https://github.com/rpmessner/docket/blob/7f73d406420e0622c4d487ed860725aa994956eb/docket-jaj/guard-error-wide/build-after.png?raw=true)

- **Guards:** a real agy 1.6.4 coordinator ran in a private Herdr. `git status` ran. A bare `rm`, a push to main and a pinned merge without Approve were refused, and the recording forge got no merge call.
- **Its role and messages:** the coordinator read its role and filed a scratch question. After a resume, it received a simulated build report and docket's notice that a question was answered.
- **Resume:** closing the agy terminal and resuming twice kept the same conversation (it recalled a phrase from before). A clean-exit regression test failed before the fix and passes after it.
- **Checks at the final head:** these passed with a private empty data folder:
  - formatting and clippy with warnings denied;
  - the no-desktop build and the desktop build;
  - the coordinator controls test;
  - `cargo deny --locked check`, lint floor, text guard, the script and Mac tests, and `docket check`.
- **Workspace tests:** one failure, main's known `owner_unfixable_picture_offers_send_back`, which docket-4u1 is fixing.
- **Not verified:** a second-machine run. Remote request handling shares the direct launcher, and docket-v33 is deleting that remote code.

## Merge Danger

**Door:** two-way. Claude Code stays the default, and an unsaved or missing agy choice falls back to the Claude choices.

**Blast Radius:** medium. It's the start, resume and focus path for project coordinators.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
