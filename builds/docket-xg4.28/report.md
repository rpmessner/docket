# Board sections picture round (docket-xg4.28)

## Recommendation

Pick **Ruled list**. The thin rules separate Finished from the filled rows for open work, and the right-aligned counts are easier to scan. **Inset rows** keep each count closer to its title and make the centered disclosure more obvious, but their fills look more like open work.

The throwaway prototype is committed at `4a3a92411880b69d8c18676d9c371f9739f497bf`. Nothing was merged, pushed, or opened as a PR by the build. The coordinator published only the pictures. No preview remains running.

## Evidence

Local captures: `~/dev/utils/boardsections/.pi/design/docket-xg4.28`. Design pack: `evidence/design-pack.md`. The published option slugs are `ruled-list` and `inset-rows` for every change. The real Board rendered a made-up atlas repo in private headless Sway. At 658 × 618 the two Building cards are below the fold in today's Board. At both pictured widths they are in view ahead of Finished in both proposed layouts. The expanded pictures use a taller window to show all eight rows and `Show fewer` in one frame. In the urgency-order pair, all five sections appear in the approved order.

### Compact at 658, dark (`compact-658`)

Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/compact-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/compact-658/ruled-list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/compact-658/inset-rows.png?raw=true

### Compact at 1198, light (`compact-1198`)

Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/compact-1198/ruled-list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/compact-1198/inset-rows.png?raw=true

### Expanded at 658, dark (`expanded-658`)

Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/expanded-658/ruled-list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/expanded-658/inset-rows.png?raw=true

### Expanded at 1198, light (`expanded-1198`)

Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/expanded-1198/ruled-list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/expanded-1198/inset-rows.png?raw=true

### All five sections at 1198, dark (`urgency-order`)

Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/urgency-order/ruled-list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1a5708894836592ccb506f6d8571ae14738ca970/docket-xg4.28/urgency-order/inset-rows.png?raw=true

## UX critique

- **Hierarchy and density.** Both make the open work visible first and keep later finished epics behind `Show all 8`. Inset rows retain more of the visual weight of open-work tiles.
- **Composition.** Ruled list aligns counts across rows, but each count is distant from its title at 1198. Inset rows use one 12 px gap to keep the pair together. Both remain one line in the pictured data.
- **Color.** Finished tally text measured at least 6.0:1. The Inset rows disclosure border measured 3.36:1 in dark and 3.52:1 in light against the Board. Brand lens skipped: no repo brand files.
- **Affordance finding.** Ruled list's `Show all 8` really is an underlined link in a filled box. `kit::face` gives `Kind::Link` the rest-state surface fill and `kit::link` adds the underline. It is a minor mixed signal. The recommendation is for the pictured layout. If the box feels too heavy, propose an unfilled accent disclosure as a separate visual change. The product control should have button semantics and expose its expanded state.
- **Typography finding.** The small sans IDs under Outside epics are existing behavior. `board::standalone::tiles` uses an 11.5 px `Div` with no mono override. `board::Project::content` uses `Theme::ticket_id_cached` for epic IDs. Leave the standalone rows alone here as required. A separate consistency fix could use `Theme::ticket_id_cached` there too.

## Review notes

- **Standards.** No open Critical or Important findings. During capture, a second GPUI hover style caused a panic. Removed the duplicate so the rows use the existing tile handlers, rebuilt without warnings, and recaptured. The prototype is gated to the local single-repo Board. Production state-machine design was not reviewed for this picture round.
- **Spec.** No open findings for the pictures. Both options show three most recent fixture rows with the same title and tally copy, the complete expanded list, and the unchanged filter chips. No copy change proposed. Expansion is selected at launch for the pictures. Live click and keyboard behavior, reveal and scroll, per-repo retention, chronological sorting for real data, and the Finished filter acceptance checks remain product work. The fixture assigns newer close dates to the epic IDs the Board already lists first.
- **Risk.** No persistence, wire format, public API, shared config, or concurrency change. Private scratch state was discarded. No scratch Docket or Sway process remains from this build.

## Verification and recorded checks

- `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo build --locked -p docket-cli` exited 0. `python3 scripts/board-sections-prototype.py target/debug/docket` produced 11 PNGs. The pinned Git blobs match all 11 local PNGs byte for byte.
- `docket check` in the ticket repo returned `valid: true`, with unrelated ticket warnings and no errors.
- No product gate for the disposable design branch. The following checks are recorded for HEAD `4a3a92411880b69d8c18676d9c371f9739f497bf` in `gates.json`:

```sh
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.28 --gate 'git diff --check HEAD^ HEAD' --gate '/usr/sbin/mise exec -- cargo fmt --all --check')
```

```text
check_gate docket-xg4.28: ok
gates design/docket-xg4.28-board-sections: ok
```
