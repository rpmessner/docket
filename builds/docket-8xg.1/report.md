# docket-8xg.1: Pause and Resume mockups

One option, A. Keep Pause beside Approval until `docket-euh.5` moves it behind `⋯`. Put Resume in the notice that explains the pause, and keep Approved separate. The epic confirmation puts the counts and downstream effect above the action. #647 changes the buttons to raised keys, makes Approval an unboxed trigger, and removes the fill from the Approved receipt. The Pause until field keeps its border. These pictures use the base reader controls.

Design pack: `~/dev/utils/docket/builds/docket-8xg.1/evidence/design-pack.md`.

## Pictures in evidence order

Folder: `~/dev/utils/docket-worktrees/docket-8xg.1-pause-design/.pi/design/docket-8xg.1/`.

| Order | Before and A | Change |
| --- | --- | --- |
| 1–2 | `ticket-approved-1600/before-ticket-approved-1600.png`, `ticket-approved-1600/A-ticket-approved-1600.png` | Approved ticket offers Pause. |
| 3–4 | `pause-question-1600/before-pause-question-1600.png`, `pause-question-1600/A-pause-question-1600.png` | Epic confirms that 2 tickets wait, 1 running build finishes, and the printable timetable also waits. |
| 5–6 | `epic-paused-1600/before-epic-paused-1600.png`, `epic-paused-1600/A-epic-paused-1600.png` | Epic names who paused it and until when. The running child stays Building. |
| 7–8 | `ticket-paused-1600/before-ticket-paused-1600.png`, `ticket-paused-1600/A-ticket-paused-1600.png` | Ticket shows its pause separately from its approval. |
| 9–10 | `paused-until-1600/before-paused-until-1600.png`, `paused-until-1600/A-paused-until-1600.png` | The pause names the ticket that ends it. |
| 11–12 | `resumed-1600/before-resumed-1600.png`, `resumed-1600/A-resumed-1600.png` | The ticket reads Ready again and offers Undo. |

The before pictures repeat the nearest current state for the same example. All frames use a 1600 px light window, cropped to the reader without tab bars. There is no Triage screen change or separate narrow layout option in this round.

Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/ticket-approved-1600/before-ticket-approved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/ticket-approved-1600/A-ticket-approved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/pause-question-1600/before-pause-question-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/pause-question-1600/A-pause-question-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/epic-paused-1600/before-epic-paused-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/epic-paused-1600/A-epic-paused-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/ticket-paused-1600/before-ticket-paused-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/ticket-paused-1600/A-ticket-paused-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/paused-until-1600/before-paused-until-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/paused-until-1600/A-paused-until-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/resumed-1600/before-resumed-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e7e567a547fa67b0c3bfc8468da4a05614e2cb6c/docket-8xg.1/resumed-1600/A-resumed-1600.png?raw=true

## Review notes

- **Standards:** No Critical or Important findings. The prototype uses the reader and its existing controls. It renders named fixtures, not a feature state machine. The prototype adds no event handlers to the new controls.
- **Spec:** Fixed the conflicting Ready label on paused work and moved Resume into the pause notice. The approval receipt remains on every frame. The proposal pictures manual Resume and a completion condition. The picker interaction, immediate Pause undo receipt, save failures, keyboard behavior, and product behavior remain for the build.
- **Risk:** No persistence, wire, public API, configuration, or concurrency changes. The images use static scene data and a recorded build roster in an isolated sample repository. Production permission checks and scheduling are out of scope and unverified.

## Verification

Throwaway commit: `96f1d2ceb21bcaa69a821bf204e5966456d2e22c`. Base: `43534e08d5c188a916a023470742feadb6721a35`.

The baseline and the prototype compiled with `nice -n 19 env CARGO_BUILD_JOBS=3 … /usr/sbin/mise exec -- cargo build -p docket-cli --locked`. The capture driver at `/var/tmp/docket-8xg.1-pause-design/capture.py` checked both readers in private headless Sway. It checks for each example title, approval, and the proposed state and action labels. I inspected the crops for layout and text. `cargo fmt --all --check` and the three-dot `git diff --check` against the base passed at this commit. `docket check --json` returned `valid: true` in the main checkout, with existing ticket warnings.

The epic question takes space from the reader, so Documents → None falls below the fade in the unscrolled picture. The actual pane scrolls: a wheel event in private Sway brought Documents → None into view while the question stayed visible. Probe frame: `/var/tmp/docket-8xg.1-pause-design/raw/scroll-probe.png`.

No product gate is listed for the mockup-only branch. No tests, preview, or owner window. Build and capture terminals: `t9yz`, `t9z1`, `t9z6`, `t9z7`, `t9z8`, `t9z9`, `t9zb`. No child agents.
