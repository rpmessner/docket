# Go approval cards with defect pictures

## Options

- **Thumbnail strip (recommended).** Put up to three previews below the title and open the existing viewer from a thumbnail or the count.
- **Lead picture.** Show the first attachment at 252 × 140 px and open the existing viewer from it or the count.

The strip shows at a glance whether the filer compared multiple layouts. It also takes about 90 px less vertical space. Choose the lead picture if seeing detail without a click matters more than seeing all previews. Both options flag a path in prose as not attached and ask for a picture when none was provided. **Approve** and **Keep in Backlog** are unchanged.

## Filing proposal

Use a CLI-managed `## Pictures` list in the ticket Markdown. Keep the paths or pinned URLs in Git, not the pixels. For a public project with public evidence, attach an explicitly published, same-project `pr-assets` URL pinned to a full commit. For a private, unlinked, or local-mode project, attach a relative PNG in the host ticket checkout's git-ignored evidence. Follow the question evidence policy, including the local setting from `docket-e7x.5` once available. Do not turn a local path into a public upload. A paired window should request known local attachments from the project host, not read the viewer's own filesystem.

Proposed command shapes, not implemented:

```sh
docket new 'Export button clips at narrow widths' --type bug --labels design --body "$proposal" --picture "$reference"
docket attach harbour-k0e --picture "$reference"
```

`--picture` can repeat, in viewer order. Validate explicit references; do not follow paths named only in prose. Recommend **warn, don't refuse** when filing a visual bug with no picture. Intermittent and private defects still deserve a record. The filing warning should name the missing attachment and print the repair command. The skills-side rule should tell filers to capture the defect when possible and set **Visual change** correctly, not to mark it `No` to avoid the warning. An invalid attachment supplied explicitly is an error, not a reason to silently drop it.

## UX critique

| Lens | Thumbnail strip | Lead picture |
| --- | --- | --- |
| Hierarchy | Pass: title remains the entry point. Small captures sit between the title and the explanation. | Minor: a bright capture can pull the eye off the title in dark mode. Keep the 140 px cap and avoid stretching to full width. |
| Composition | Pass: equal frames sit on one row. The count is grouped with its heading by proximity. | Pass: preview, label, and viewer link line up at the left. Earlier crops cut the picture off in light mode; the fixed-size frame preserves it in the final capture. |
| Typography | Minor: the 116 × 66 px previews cannot carry screenshot text. Open the viewer for detail rather than enlarging all previews. The heading and viewer label match the card's 12 px metadata. | Pass: most fixture labels read at native size. Fine text still belongs in the viewer. |
| Color | Pass: the viewer link uses the card accent, at 7.79:1 against the dark background and 7.36:1 against the light background. The missing row has a label and icon rather than a color-only signal. | Same. The picture itself can be bright in a dark card, so keep the neutral frame. |
| Density | Pass: three previews fit the sidebar in the fixture. Keep extras in the viewer and let the count say how many there are. | Minor: the lead hides differences between captures until the viewer opens. Keep the count visible without hover. |
| Affordance | Minor: a framed thumbnail can read as static beside a clearly link-like label. In the real build, make the entire thumbnail a focusable opener, with a visible ring and accessible name. | Minor: the lower link is clear, but the lead preview needs the same full-frame click and keyboard target. |

The shared no-picture notice is calm and explicit. Approval still has one filled primary button. Brand lens skipped: no `mood.md`, `voice.md`, or `tokens.md`. No viewer interactions or focus states were implemented in this mockup.

## Evidence and review

Design pack: `~/dev/utils/docket/builds/docket-1ph.12/evidence/design-pack.md`. Image folder: `~/dev/utils/docket-1ph.12-defect-pics/.pi/design/docket-1ph.12`. Left is the 409 px framed Review desk sidebar in a 1198 px dark window; right is the card in the 658 px light window. Native GPUI captures came from a private headless Sway session with made-up Harbour Reports tickets. No owner window was opened.

**Standards.** Reviewed `29730edb...c2cda291`. The prototype changes rendering only when launched with its explicit fixture settings, adds no approval transitions, and uses the existing text, theme, and action rail. The test-only compositor click helper and fixture title matching are throwaway code, not product seams. No Critical or Important findings.

**Spec.** Verified four states, each with a before picture, and two layouts for attached pictures. Shared missing states appear once. A first capture pass showed the wrong ticket after going back to the queue; corrected the list offset and checked all 20 final card crops against their fixture titles. Reviewed the actual one- and several-picture renders after fixing the lead crop. No open Critical or Important findings. Storage, cross-machine bytes, filing checks, and viewer interaction remain work for the selected design, not claims of this round.

**Risk.** No change to persistence, wire format, shared configuration, or approvals. Only fabricated image data was published. All private compositor and window PIDs exited; no test agent sessions were started. Build terminals: `t69g`, `t6b2`, `t6bg` (all exited).

**Verification.** Prototype commit `c2cda29196d7c402d4ae0d242a1d66326d4fc4f6`. `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` passed. `python3 scripts/prototype-defect-pictures.py /tmp/docket-defect-pics.NkHJ0g capture "$PWD/target/debug/docket"` produced 10 PNGs; all 10 match the pinned GitHub blobs byte-for-byte. `git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD` and `/usr/sbin/mise exec -- cargo fmt --all --check` passed at that HEAD. Main checkout `docket check` returned `valid: true`, with existing ticket warnings. No `closeout.py` gate was listed for this design-only round.

## Pinned images in evidence order

One picture, current and Thumbnail strip:

Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/one-picture/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/one-picture/strip.png?raw=true

Several pictures, current and Thumbnail strip:

Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/several-pictures/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/several-pictures/strip.png?raw=true

Path in body only, current and shared notice:

Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/path-only/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/path-only/not-attached.png?raw=true

No picture, current and shared notice:

Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/no-picture/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/no-picture/not-attached.png?raw=true

Lead picture for one and several pictures:

Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/one-picture/lead.png?raw=true
Image: https://github.com/rpmessner/docket/blob/da43f15a6542cc33036fcb504b7ede182813718c/docket-1ph.12/several-pictures/lead.png?raw=true
