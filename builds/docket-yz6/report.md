# docket-yz6 design report

**Recommend Ticket mark.** Both options put only `tour-1.1` in Blocked as `Held · state unknown`. Ticket mark puts `Hold unreadable` on the card and `Update docket to read it.` under the reader title. Project notice puts the record name and update hint above both panes. It is harder to miss, but you have to match the ticket ID yourself, and it stays visible while you read unrelated work.

## What happens today and what the build must preserve

On base `793ad202`, one scratch hold with an unknown field empties both Board and Questions. In that same project, `ready --go --json`, `ready --go --unclaimed --json`, `capacity --json`, and `stalled --json` each exit 2 with no rows. The failure stops those reads for every coordinator in that project, not just the affected ticket. The current base does not return the ticket as either Ready or Held.

The build must keep the rest of the project readable. The affected ticket is held with unknown state, not ready or unclaimed. Do not start it or grant it a slot. Capacity still counts a build that is independently observed running. `stalled` reports the unknown hold rather than calling the ticket stalled or unclaimed. Other tickets continue normally. Owner approvals and merge receipts stay fail-closed. The mockup changes rendering only; these CLI and core changes are for the product build.

## Pictures

Folder: `~/dev/utils/unreadablehold/.pi/design/docket-yz6/`. All 13 PNGs match the pinned `pr-assets` blobs. The Questions pictures use one unreadable question instead of one unreadable hold, so you can see the warning alongside a question that remains answerable.

Evidence order: the Board (wide) before picture, then all six Ticket mark changes, then the same six Project notice changes. For both options the change names map to `board` (Board wide), `board-narrow` (Board narrow), `reader` (Ticket reader wide), `reader-narrow` (Ticket reader narrow), `questions` (Questions wide), and `questions-narrow` (Questions narrow).

Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/board/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/board/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/board-narrow/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/reader/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/reader-narrow/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/questions/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/questions-narrow/ticket-mark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/board/project-notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/board-narrow/project-notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/reader/project-notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/reader-narrow/project-notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/questions/project-notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/669de7dc2fb30ed1198bdbe3833eb4274ce9361b/docket-yz6/questions-narrow/project-notice.png?raw=true

## Review notes

- **Standards:** No open Critical or Important findings for a throwaway prototype. The forced Blocked placement uses an in-memory Board override; it never writes a slot record. Do not port the fixture ID, environment flags, or substitute slot marker into product code.
- **Spec:** Fixed two findings. The Questions notice was below the fold, so Ticket mark now places it below the Questions heading. Both options had shown the affected ticket in Ready. Both now put it in Blocked, mark its state unknown in the reader, and remove its `No blockers` text and approval footer. No open design-round findings. Go marks and steps were not separately pictured. Product readers and action rules remain unimplemented.
- **Risk:** The diff changes no product readers, stored records, wire formats, shared config, or dispatch. The before run proves the base failure; the after runs prove the visual treatment only. Do not infer missing approval, an absent hold, or permission to start from an unreadable record. Approvals and merge receipts were outside this round.
- **Rendered UX:** Ticket mark keeps the warning next to its ticket. Project notice trades that proximity for one fixed warning above the panes. Both fit at 1198 and 658 px, keep the readable question's controls visible, and use plain text rather than a false update button. The dark-theme warning label has 7.2:1 contrast on its notice background. Other themes were not captured. See `evidence/design-pack.md` for the screen and copy review.

## Verification and close-out

- Throwaway commits: `25f2facee41553b33806925efc88594487243d0f` and `73f695d39f0aaa3ec21112bb4627178c915fe034`. Worktree clean. Only the coordinator published PNG assets.
- No formal gate was listed for this mockup round. Checks used: `CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 nice -n 19 /usr/sbin/mise exec -- cargo build -p docket-cli --locked`; `python3 scripts/prototype-yz6.py before .pi/yz6-lab/docket-base`; `python3 scripts/prototype-yz6.py options target/debug/docket`; `/usr/sbin/mise exec -- cargo fmt --all --check`; and `git diff 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD --check`. Build, captures, format, and diff checks passed. `docket check` reported `valid: true`, no errors, and existing repo warnings.
- No scratch window remains. Scratch terminals: `t378`, `t37b`, `t37d`, `t37q`, `t37x`, `t37y` (all finished). Docket's fixture run implicitly started an isolated `herdr-core` (PID 1804905) under `.pi/yz6-lab/run`; I left it alone under the no-stop rule. The owner desktop was not used.
- Remaining: owner's design pick, then product implementation and a regression test using actual unreadable records. No live preview or Try it for this mockup round.
