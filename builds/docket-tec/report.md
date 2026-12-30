# docket-tec build report

Merged `78556ec4` (#697) as `32c8b486`, then `cb4a6a98` (#689) as `736b2350` on the PR #696 branch. Both merges were clean. The ticket patch has the same stable patch ID at each base, and the board updates and slot ledger changes from main are intact. The branch is unpushed.

## Try it

Open the merged build with `/var/tmp/docket-tec-959e/bin/docket-736b ui`. The machine tabs, Add machine, and Pairing are gone. **Needs you** still opens this machine's decisions across projects. `ui --help` lists `--swipe-log` but not `--machine`.

The four pictures compare `cb4a6a98` with `736b2350` using the same made-up fixture and normal desktop profile. The before and after pairs match the pictures taken at `78556ec4` and `32c8b486` pixel for pixel. Only the left side of the top bar changes. The fixture's issue-chat notice appears in both builds.

At `78556ec4` and `32c8b486`, a separate relaunch check with the same saved `workshop` tab opened the remote view on main and Local Home on the branch. The next merge did not touch the window code.

- 972 × 595: [before](evidence/before-972x595.png) · [after](evidence/after-972x595.png)
- 1642 × 685: [before](evidence/before-1642x685.png) · [after](evidence/after-1642x685.png)

## Checks

- Rust 1.101.0: all 15 focused window tests and 16 CLI tests passed after each merge. The desktop builds, formatting, `git diff --check`, and `docket check` passed on the final comparison. The first merge also passed lint floor and the text guard. Python ran 116 script tests and 36 Mac tests, with one Mac skip. Window doctests had no cases.
- The warnings-denied no-desktop build passed at `32c8b486`. It fails with the same `unused_qualifications` finding at `crates/docket-cli/src/connect/ledger.rs:140` on both `cb4a6a98` and `736b2350`. The desktop builds succeed with that warning. The upstream fix is PR #698; this branch does not include it.
- The full gate was not rerun this round. The previous round recorded main's Clippy findings, the known `owner_unfixable_picture_offers_send_back` failure, and the two D-Bus advisories on unchanged dependencies. Logs are in `/var/tmp/docket-tec-959e/`.

No scratch window or compositor remains open.
