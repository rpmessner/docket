# Work approvals context mockups

I recommend **Compact lines**. The labels stay in the same place when you open a proposal, and the three collapsed rows take 56 fewer pixels than Context panel. The wide Context panel is worth choosing if you usually read the proposal answers and ticket context together: the expanded crop is 54px shorter at 1198, though it is 55px taller at 658.

- **Compact lines** puts aligned labels under each ticket header and keeps the proposal answers full width below them.
- **Context panel** groups facts in a card that sits beside expanded answers at 1198 dark and above the answers at 658 light.

Design pack: `builds/docket-c9s.3/evidence/design-pack.md`. It contains the full critique and current data references. The mockups use invented data and are not a product change.

## Where the four facts come from

- **Epic:** follow `Ticket.parent` to the nearest epic and use its title, `For you` answer, and graph closed/total count. There is no dedicated one-line goal field.
- **Dependencies:** use `Ticket.blocked_by` for waits and reverse direct edges for unblocks. Resolve names from the loaded ticket records. The ranker's transitive unblock count is not this list.
- **Queue:** `Queued.place` and `Reading.free` describe the current ranked queue. No current position exists for an unapproved ticket. “Would enter at #1” is fixture copy; a live forecast would need a read-only admission preview.
- **Origin:** the filing date and optional `discovered_from` source ticket exist. Inbox and owner requests carry some of their own provenance, but there is no general ticket origin that names who raised it, from what, and when. Do not substitute the filing date or an arbitrary note as if it were provenance.

## Critique and review

- **Compact lines:** good for comparing the same field across rows. If picked, give the first proposal answer a 12px gap after the fact list. Keep 12px text for metadata only; test long real values before settling their type size.
- **Context panel:** separates proposal and context most clearly in the wide expanded view. In the narrow expanded view the nested fills compete for attention. Use a neutral panel rather than emphasizing both the fill and border. Keep wrapping long facts instead of clipping them.
- Both keep the title and existing buttons prominent, use no new controls, omit irrelevant groups for the standalone ticket, and fit the pictured content without clipping. Context text meets 4.5:1 on all four sampled expanded surfaces using the theme colors. The pack records separate findings for hierarchy, composition, type, color, density, and affordance.
- **Standards:** ready for the throwaway branch. The environment choice and fixture stay in `go/new/context_mockup.rs`. `go/new.rs` arranges the existing answer element without adding a transition. No Critical or Important finding. Product integration and lint coverage were outside this round.
- **Spec:** ready for the pictured pick. The child shows all four facts, including both dependency directions, in both widths; the standalone row has neither an epic nor dependency placeholder. The same epic, child, and standalone ticket appear in Before. No action handlers, state words, or tabs changed. No Critical or Important finding. No live queue, remote data, or origin integration was built or exercised.
- **Risk:** not applicable. No persistence, wire format, public API, shared config, or concurrency change.

## Verification

Prototype commit `0b896014d60af6c8ecf98e1d43f6bfb3fd627775` against `29730edbf4c0191cd17c404208c147a63857b16d`. No full gate or test suite for this design-only round; no `--gate` commands were listed. Native build terminal `t676` exited 0 (`nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked --offline`, 8.53s incremental). `cargo fmt --all --check` and `git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD` passed at the final commit. Offline `docket check` in the main checkout returned `valid: true` with unrelated ticket warnings.

Inspected 12 native PNGs cropped to the Work approvals rows. The launch script checked the private Docket PID, scratch checkout, Sway window bounds and Go view, and the images show the same proposal open for each comparison. `magick identify` confirmed all crop dimensions. All 12 files matched `git show` from the published `pr-assets` commit byte for byte. No test sessions were started. Build terminals `t66r` and `t676` exited. The recorded capture PIDs are gone. No preview or Try it for a design-only round.

Remaining: owner chooses a layout. The implementation round must define preview ranking and handle missing provenance without inventing it. No product branch was pushed, opened as a PR, or merged.

## Published pictures

Local folder: `~/dev/utils/docket-c9s.3-context/.pi/design/docket-c9s.3`. Changes in order under both options: wide dark rows, narrow light rows, wide dark expanded proposal, narrow light expanded proposal. The Before for each change is shared.

Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-1198-dark/compact-lines.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-658-light/compact-lines.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-1198-dark/compact-lines.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-658-light/compact-lines.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-1198-dark/context-panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/rows-658-light/context-panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-1198-dark/context-panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/25bd411fdfb23a6cb94fc7d721c8816d361aa10c/docket-c9s.3/proposal-658-light/context-panel.png?raw=true
