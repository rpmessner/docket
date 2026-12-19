# docket-4kb.10 · Work approvals design round

I recommend **Sections**. It matches Backlog and leaves more room for long titles at 658. **Ledger** brings more rows into view and aligns states for scanning. Both show one Approved heading, no Show link, one strip with two independent Undo actions, and owner links only when there is something to act on. The only red group in Work approvals is work with nobody on it.

Folder: `~/dev/utils/docket-goredesign/.pi/design/docket-4kb.10/`. Current row/banner inventory with next actors: [states.md](evidence/states.md), also in that folder. `today-narrow.png`, `today-658.png` and `today-1198.png` are local references only.

## Options and changes in evidence order

Sections → go-narrow, go-658, go-1198. Tinted section bands, ticket numbers above titles and quiet states at right. At minimum width, action pairs move under the title.

Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-narrow/sections.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-658/sections.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-1198/sections.png?raw=true

Ledger → go-narrow, go-658, go-1198. Ruled groups and separate number, state and description columns. At minimum width, titles lead decision rows and state leads quiet rows.

Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-narrow/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-658/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cee53e9583ff487196fd5533c6f32a7bba224098/docket-4kb.10/go-1198/ledger.png?raw=true

## Design pack

Data: skipped, no table or column changes. State: skipped, no state table or event changes. Flows: skipped, both prior tests pass. UI: static GPUI views above, rendered inside the real window with `Shell::shot`. No live data or desktop windows. Three new tickets and one finished epic need decisions. The existing tab badge counts the three proposals, not epic closure. Of 30 approved tickets across six epics, four have owner links, seven show quiet states, 17 share a running dependency and two are stuck. Narrow disclosures retain ID and state; at 658 long secondary summaries use an ellipsis. Expansion is intended to show full text and eligible withdrawal actions, not a menu. Proposal detail stays available via the reader. The Builds control stays in the footer.

Empty: “Nothing is waiting for your approval.” Loading: retain “Updating Herdr…” or “Saving…” while pending. Partial: keep available rows and identify unknown build state, never infer nobody is working from missing evidence. Errors: retain the existing specific reason and retry/dismiss path. Success: each reversible result gets one line with Undo in the shared strip. No extra receipt history or changes to permissions.

## Verification and review

- Whole windows: 960×1810 (minimum 300 split, 299 after inset), 658×1430, 1747×1358 (1198 usable). Inspected all six at native size. GPUI assertions checked 65 text/control rectangles per narrow option and 72 per wider option against the pane and pairwise for intersection. Zero outside or overlapping in 418 checks of boxes. End markers cleared the pane bottom by 37/103, 35/167 and 100/200 px respectively, Sections/Ledger. These are box checks plus visual inspection, not glyph-level instrumentation. Fixture included a 160-character title, 90-character epic and docket-dnc.37.17.
- UX critique: major composition issue in drafts (unrelated sample project and partial final List row) fixed with a shared scratch fixture and whole-row window heights. Minor density/hierarchy issue (similar minimum layouts) fixed by leading Ledger with title/state. Affordance: underlined Rail links, no jump chevron; chevrons denote inline disclosure only. Law of common region: one shared receipt surface ties both Undo controls to their results. Typography and semantic colour: no visible clipping or colour-only statuses in the proposals. Brand lens skipped: no mood/voice/tokens file. Interaction, keyboard and alternate themes are not tested by these static views.
- Standards against `54801811124c59f3cb0c927a8e9f59c67fc37d3b`: fixed disallowed Cell and file writes, split overlong fixture functions, no lint exceptions. No open critical or important findings.
- Spec: fixed mismatched fixture context and checked every published image. No open critical or important findings for the mockup round. Not judging production routing, eligibility or transitions from simulated rows.
- Risk: `go.rs` and `go/view.rs` study selector and render branch are test-only, default off. Existing `input_tests::approved_work::approved_work` passed (1/1). No production persistence, shared config, wire, public API or concurrency changes.
- `cargo test -p docket-window --locked capture_approvals_round -- --nocapture` with `ROUND_DIR` set to fresh output: 1 passed, 0 failed. Rerenders byte-identical to the six files; all six Git blob IDs match `pr-assets` at `cee53e9583ff487196fd5533c6f32a7bba224098`. Focused Clippy with warnings denied passed. `git diff --check` clean. Main `docket check` valid, no errors; unrelated idle-claim warnings. Full gate skipped per t1fx's explicit mockup-round instruction.

Throwaway commit `65aff98c6662c5dbfc116a6a7e6d6769ecab847b`. No push, PR, product build, Try it or child terminals. Next: owner picks a layout; implement separately from the base, including real disclosure and link behavior and text-run checks. Do not merge the prototype.
