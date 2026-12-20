# docket-nwi.17 design round

Recommend **Detail under status**. It keeps the explanation with the label you scan for place in line, deadline, or warning. At the pictured width it leaves 160 more pixels for long reasons. **Detail under ticket** keeps the same explanation beneath the title for readers who scan by ticket first. The layouts converge in a narrow pane.

Design pack: `builds/docket-nwi.17/evidence/design-pack.md`. PNG source: `~/dev/utils/slotrows/.pi/design/docket-nwi.17/`. Use the four shared `details/` images for both options in the pictured question. Their `status/` counterparts are byte-identical, so the question needs only 16 distinct URLs.

## Detail under ticket (`details/`)

Waiting new start
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/waiting-new.png?raw=true

Waiting design round
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/waiting-design.png?raw=true

Waiting fix round
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/waiting-fix.png?raw=true

Granted
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/granted.png?raw=true

Lapsed
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/lapsed.png?raw=true

Running without a grant
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/running-ungranted.png?raw=true

Loading
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/loading.png?raw=true

Error
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/error.png?raw=true

Empty
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/empty.png?raw=true

Parked
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/details/parked.png?raw=true

## Detail under status (`status/`)

Waiting new start
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/waiting-new.png?raw=true

Waiting design round
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/waiting-design.png?raw=true

Waiting fix round
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/waiting-fix.png?raw=true

Granted
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/granted.png?raw=true

Lapsed
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/lapsed.png?raw=true

Running without a grant
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/running-ungranted.png?raw=true

Loading
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/loading.png?raw=true

Error
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/error.png?raw=true

Empty
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/empty.png?raw=true

Parked
Image: https://github.com/rpmessner/docket/blob/6498ce1be5c474e69f01fe86fc1f5537c246451e/docket-nwi.17/status/parked.png?raw=true

## Review and verification

- **Detail under ticket:** Minor hierarchy and density tradeoff. You move right to find the explanation, and the indent gives long reasons less room. It keeps the explanation aligned to the title and leaves the neighboring row unchanged.
- **Detail under status:** The label and reason read together, and the comparison row keeps the same columns. I dropped an earlier right-hand column because the neighboring row no longer lined up and the list of jobs ahead wrapped too early.
- **Both options:** The 12 px detail text matches the desktop ledger scale. The deadline and warning remain visible with the row collapsed. Color reinforces words instead of carrying meaning by itself. Minor open affordance issue: “Try again” does not name a visible action. Keep the specified copy until the real build decides how retry works.
- **Standards:** The local prototype is isolated from the real Herdr client and changes no persisted data, wire types, or public APIs. The full gate failed on four prototype-only Clippy errors and one doc warning at `3e40455c21441fe7042fc213caf06b91aab4f220` (`builds/docket-nwi.17/gate-fail-1.log`); the coordinator waived the gate and requested no more commits for this discarded branch.
- **Spec:** Captured and reviewed all ten states per option. The examples use the ticket's copy. The mockups do not implement the shared queue read, ready-wake behavior, live retry, or the product render tests. Those remain for the real build after the owner picks an option.
- **Evidence:** `cargo build -p docket-cli --locked` and `cargo fmt --all --check` passed. All 20 snapshots came from the native Go pane in headless Sway using synthetic tickets, at the same window size and split. I checked the longest line at a narrower split and matched all 20 published GitHub blob hashes to the local PNGs. `docket check` reported no errors. No scratch compositor or app process remains. Command terminals `t32p`, `t32s`, `t32t`, and `t32v` exited. No test-agent terminals were started.

Prototype commit `3e40455c21441fe7042fc213caf06b91aab4f220` is local only. No product branch was published or merged.
