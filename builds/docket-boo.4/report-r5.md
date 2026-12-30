# docket-boo.4: PR #664 recapture after #665

Captured: 82dc6e7905de64bf6529cdf0b593860505478108 2b5ce4e39211b22c86b0d42f0aa0c029ab7c8f5c

The worktree already contained the merge of #665. Fetch and merge reported it was up to date. The full gate passed on that commit with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, including the shared-control check and all 1,271 window tests. No fixes or push were needed. A fresh fetch confirmed the capture base was still the tip of `origin/main`.

Recaptured all five [manifest pairs](evidence/manifest.json) and the supplemental light and dark views. Both sides used normal `cargo build --locked -p docket-cli` binaries in the same private 1600 × 1000 Sway session. They shared the Field Guide fixture, the Herdr stub, and a local Git origin with no GitHub connection. I kept the prior fixture's Git date so crossing UTC midnight didn't change the List's age labels. The filenames and manifest are unchanged. No scratch window remains.

Compared all 38 PNGs with the preceding round. Thirty match byte for byte, including every manifest image. Eight differ only in the footer action row: #665 adds **Do first** after **Pause** and shifts the existing buttons left. This appears in the Building, Finishing up, On deck, and Stuck readers in both themes. The fixture's CLI status and reason output also matches the preceding round.

To try it, narrow the [List pane](evidence/r3-after-dark-list-narrow.png). The status and reason move beneath the ticket title. Click **1 stuck** in the footer. Only the failed Field Guide build should remain in List, not the ticket that's finishing up. The captures use synthetic data, not live projects.
