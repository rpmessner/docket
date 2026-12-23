# docket-c9s.4 design round

Recommend **A. Card shortcut**. It opens the build directly from the ticket card without repurposing Coordinator Focus. The owner choice is `docket-q-5299d929a1b8f873`.

- **A. Card shortcut.** A trailing terminal icon on Board, Work approvals, and readable Graph cards opens that ticket's build in Herdr. The ticket reader stays unchanged. Graph drops the icon in compact or preview nodes, and leaves room for an existing badge.
- **B. Reader button.** A labeled **Open build in Herdr** button beside Close opens that ticket's build from the reader only. Board, Work approvals, and Graph stay unchanged.

Both options show plain **Runs on studio** for a known build on `studio`, with the real machine name in place of `studio`. Neither adds a control for a ticket with no build or when Herdr is absent. A stale press replaces the control with **This build ended.** on the same card. No product code was built for delivery, published, or merged. The Rust and capture-script changes are throwaway prototype commits.

## Review and verification

- **Standards:** adapted the old prototype to the base's current Board state, Graph rendering, and Herdr fixture type. The focus outcome is a stub, not a production state machine. No Critical or Important code finding for throwaway scope.
- **Spec:** captured live, ended-on-press, and no-build states at 1198 px dark and 658 px light, with a baseline for each. The 16 PNGs show the Board and reader alternatives, plus readable Graph and Work approvals examples. The blocked card was pixel-identical before and after in both palettes. Declined to judge real focus or routing to remote machines; neither was in the prototype.
- **Risk:** the native capture has a private Sway compositor, scratch repositories and XDG paths, a fixture-only Herdr client, and a PATH without the installed Herdr binaries. Real pointer presses on both options replaced the action with the notice. Offline fixture captures ran in both palettes and showed Board without a new action. This is app-level evidence for the mocked behavior, not for production Herdr. No scratch Docket or Sway process remains.
- **UX critique:** A adds little visual weight and saves the reader step, but the 24 px icon needs a larger hit area where space permits and a keyboard-visible focus state. B is explicit and fits at both widths, but takes another step from Board. The mock's cached Building mark can contradict its ended notice. In the real build, update the mark from the same recheck and hold the notice long enough to read. See the [design pack](evidence/design-pack.md) for every lens, the scope and wording, and the state and flow views.

Prototype commits: `1fe21d6627118ea1826f047909f897b081a8a5d5`, `c73317302f277e4d65878d60e06a4b189c6536f7`. The brief lists no product gate. `cargo build -p docket-cli --locked` exited 0 at the first commit, then the native capture and crop exited 0. The final commit only tightens the crops; `python3 scripts/open-build-prototype.py crop`, `cargo fmt --all --check`, `git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD`, and `docket check` passed, with unrelated ticket warnings. TLC explored 8 states and 15 steps with no broken rule. No product tests, live Herdr focus, or keyboard operation were run. No preview or test agent was started. Exited Herdr build and capture terminals: `t66w`, `t672`, `t675`, `t679`, `t67d`, `t67k`, `t67m`, `t67n`, `t67r`.

## Pictures

Source folder: `~/dev/utils/docket-c9s.4-open-build/.pi/design/docket-c9s.4`. The coordinator published the pictures only on `pr-assets`, commit `aa91e05705adba0c1e735d1df2ecc8efef25fb86`.

Baseline and proposal images, in evidence order. Files named `card-shortcut`, `graph-shortcut`, or `approvals-shortcut` show A. Files named `reader-button` show B. The two no-build images apply to both options.

Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-dark/card-shortcut.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-dark/reader-button.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-light/card-shortcut.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/building-light/reader-button.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-dark/card-shortcut.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-dark/reader-button.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-light/card-shortcut.png?raw=true
Image: https://github.com/rpmessner/docket/blob/aa91e05705adba0c1e735d1df2ecc8efef25fb86/docket-c9s.4/ended-light/reader-button.png?raw=true

Coordinator note (t5cg): removed Image lines for pictures that were not published to pr-assets (16-picture limit): docket-c9s.4/building-dark/graph-shortcut.png, docket-c9s.4/building-light/approvals-shortcut.png, docket-c9s.4/no-build-dark/before.png, docket-c9s.4/no-build-light/before.png.
