# docket-n0r.7 — ticket rule mockups

## Options

- **A · Inline rules (recommended).** Show exceptions and who set them directly below the ticket status. The ticket write-up moves down when there are exceptions.
- **B · Separate rules panel.** A **Ticket rules** button above **Approval** opens a panel. The write-up keeps its space, but seeing the settings comparison takes a click.
- **Shared:** The owner’s save preview says a looser rule takes effect immediately, including for a running build. The merge answer names the ticket exception under the verdict. Neither has a separate layout choice.

## Evidence

Design pack: `~/dev/utils/docket/builds/docket-n0r.7/evidence/design-pack.md`.

Pictures: `~/dev/utils/docket-worktrees/docket-n0r.7-ticket-rules-design/.pi/design/docket-n0r.7/`. Evidence order: no difference (before, A, B), stricter (before, A, B), looser (before, A, B), both (before, A, B), save preview (before, shared), merge answer (before, shared).

Captured with the real ticket reader in private headless Sway using `harbor-demo`. Baselines use the same reader with the prototype flag unset. All 16 PNGs decodable; the contact sheet, save preview and merge answer were visually checked. Capture script: `/var/tmp/docket-n0r.7-ticket-rules-design/capture.py`. No scratch GUI processes remain and no test agents were started. Build and capture terminals (all exited): `t8m8`, `t8mq`, `t8mt`, `t8mv`, `t8my`, `t8n3`, `t8n7`, `t8nc`, `t8nh`, `t8np`. OCR confirmed “Set by an agent”, “Set by you”, and “The Approve exception you set…” in all seven affected frames, with neither placeholder name left.

## Review notes

- **Standards — ready for pictures.** Diff against `ba5498a30834db773d2bd0acc1049355d15c9e12` is limited to the reader. It uses the native controls and theme. The fixture requires both the scratch ticket ID and the explicit flag. It adds no event transitions, saving or service calls. The rendered review caught clipped content in the initial frames and weak direction-label ink; the final pictures put both rows and the save action fully in view and use foreground ink for the labels.
- **Spec — ready for owner pick.** Both options cover all four states, with an actor on each exception. The stricter and looser examples use the Project Settings labels. Shared preview names the immediate effect, running build and remaining approval protections. The shared merge answer cites the ticket-level exception you set. The revised copy speaks to the owner directly instead of inventing names. No product implementation, keyboard behavior, real saves, permissions, or merge verdicts were exercised in this round.
- **Risk — not triggered.** No persistence, wire format, public API, shared config or concurrent changes.
- **Copy lesson for the coordinator:** Fictional names kept real names out of public mockups, but put the owner in the third person in their own window. For owner-facing ticket-rule evidence, check that “Set by Rowan (owner)” is absent and “Set by you” is present. This is a copy check for this surface, not the real-name publication check tracked by docket-c9s.8. No new ticket filed from the build.

## Final checks

Throwaway commits: `05ca8911c48748d58b7f6d17eaebdaa7e004a593`, then `1d448878ae6e4c39c2de056e5af45b2820ef3077` (final HEAD).

- Render build: `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.7-ticket-rules-design/target cargo build -p docket-cli --locked --offline` → exit 0, no warnings.
- `python3 /var/tmp/docket-n0r.7-ticket-rules-design/capture.py` → exit 0 in `t8np`; 12 original frames, cropped to the 16 comparison pictures.
- `git diff --check ba5498a30834db773d2bd0acc1049355d15c9e12...HEAD` and `rustfmt --check --edition 2024 crates/docket-window/src/drawer.rs` → exit 0 at the commit above.
- `docket check` in the main checkout → valid, zero errors, unrelated ticket workflow warnings.
- No `closeout.py gate` or test suite: the mockup brief lists no gate, and nothing ships from this branch.

Remaining: owner picks A or B before any implementation. The shared preview and merge answer do not require a layout pick.

## Pinned pictures

Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/none-1600/before-none-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/none-1600/a-none-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/none-1600/b-none-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/stricter-1600/before-stricter-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/stricter-1600/a-stricter-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/stricter-1600/b-stricter-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/looser-1600/before-looser-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/looser-1600/a-looser-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/looser-1600/b-looser-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/both-1600/before-both-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/both-1600/a-both-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/both-1600/b-both-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/save-preview-800/before-save-preview-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/save-preview-800/a-save-preview-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/merge-answer-1600/before-merge-answer-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8ca202b2cf951734034d86081984a7ba804bb3f2/docket-n0r.7/merge-answer-1600/a-merge-answer-1600.png?raw=true
