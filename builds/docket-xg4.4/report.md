# Build report: docket-xg4.4 (Design round: mockups only)

## Summary
Produced mockups and a design pack for **docket-xg4.4** (*Document drawer header should match the ticket reader*, Neon critique F4). No product code is kept from this round; throwaway prototype commits live on `design/docket-xg4.4` in `~/dev/utils/docket-drawerheader`.

- **Design pack:** `~/dev/utils/docket/builds/docket-xg4.4/design-pack.md`
- **Coordinator question:** `docket-q-847b0d2128714e91`
- **Image folder:** `~/dev/utils/docket-drawerheader/.pi/design/docket-xg4.4`

## Options and recommendation

Both options fix F4 at the root:
- Include `self.screen.document()` in `bookends` (`crates/docket-window/src/view/panes.rs`) so the Decisions tab bar (`1198`) and Tickets sub-tab bar (`658`) hide while reading a document, matching the ticket reader.
- Remove the floating bottom dock (`document dock`) and render a sticky top header (`t.surface`, `border_b_2` switching `t.muted` → `t.accent` on scroll) above `reader viewport` (`mx(reader_gutter).my_3().overflow_hidden()`) on `t.chrome`.
- Remove the duplicate in-body document filename heading and extra horizontal rule so the document starts directly below the sticky header with `pb_4()` bottom breathing room.

| Option | Change name | Summary | Prototype commit |
| --- | --- | --- | --- |
| Baseline | `today` | Current UI: stale Decisions/Tickets tab bar on top, floating `< ticket-id ... ×` dock at bottom, duplicate `brief.md` heading in body | `399c8339` |
| **Option A (Recommended)** | `single-row-breadcrumb` | Single-row top header matching the ticket reader's exact `58px` height and top-right `×` (`66px`) position: `[<]` + clickable `<ticket-id>` (`t.accent`) `/` (`t.muted`) `<doc-name>` (`t.foreground`, semibold, truncates with tooltip) + `[×]` | `9e83c924` |
| Option B (Alternative) | `two-row-header` | Two-row top header on the same `t.surface` + `border_b_2` bookend: Row 1 has `< <ticket-id>` back control + top-right `×` (`66px`); Row 2 has `<doc-name>` (`16px` semibold) across the full pane width, aligned flush with body text | `045789da` |

**Recommendation:** **Option A (`single-row-breadcrumb`)**. It matches the ticket reader's exact header height and `×` hit-target coordinates so switching between a ticket and its documents has zero layout jump, directly matches F4's proposed layout, and preserves ~20px more vertical reading space on both 658 and 1198 layouts. Option B (`two-row-header`) is the genuine alternative if giving long document filenames the full pane width matters more than matching the ticket reader's single-row height.

## Evidence (12 captures, `Request::Shot`, made-up data)

All 12 whole-window PNGs were captured via `docket_wire::Request::Shot` at `658×850` and `1198×850` in both dark and light themes using made-up repo data (`alpha` / `docket-dnc.37.17` / `brief.md`), inspected visually, and published to `pr-assets` at `06e23f622417d894d38db30c064c580f3616f2e3` for `docket-q-847b0d2128714e91` (owner picked **Single row**):

- Option → change/file mapping:
  - Baseline (`today`) → `current.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`
  - Option A — Single row (`single-row-breadcrumb`, recommended & picked) → `single-row.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`
  - Option B — Two row (`two-row-header`) → `two-row.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`

Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-dark/single-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-dark/two-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-light/single-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/1198-light/two-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-dark/single-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-dark/two-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-light/single-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/06e23f622417d894d38db30c064c580f3616f2e3/docket-xg4.4/658-light/two-row.png?raw=true

## Review findings (`code-review` against `399c833989b6ebd297c1913593ae1a082d5ae515`)

- **Standards:**
  - *Fixed:* `cargo fmt` diffs in `drawer.rs` and `drawer_header_mockups.rs`.
  - *Fixed:* `clippy::too_many_lines` in `reader_bar` (`drawer.rs`) and `fixture` (`drawer_header_mockups.rs`), resolved by extracting `document_bar` and `write_brief` (`d7605045`).
  - *Open:* None.
- **Spec (`docket-xg4.4` / F4):**
  - *Fixed:* Initial `single-row-breadcrumb` capture had 16px visual gap between `<` and `<ticket-id>` (wider than the 8px around `/`); grouped `[<]` and `<ticket-id>` with `gap_0()` to equalize spacing to 8px before committing `9e83c924`.
  - *Verified:* Both options hide the Decisions/Tickets tab bar while reading a document, put back + document name + close in the top header matching the ticket reader pattern, and keep prose inside `reader viewport` with no clipping behind chrome.
  - *Open:* Existing `input_tests/dock.rs` tests assert on the old bottom `"document dock"` bounds; intentionally left untouched in this mockup-only round and noted for the implementation build.
- **Risk (persistence, wire formats, public APIs, shared config, concurrency):**
  - No persistence, wire format, public API, shared config, or concurrency changes. Navigation state machine (`navigation.rs`) is untouched.

## Remaining work
1. Owner chooses between Option A (`single-row-breadcrumb`) and Option B (`two-row-header`) on `docket-q-847b0d2128714e91`.
2. Implementation build applies the chosen header on a fresh branch, updates `input_tests/dock.rs` (and adds bookend/scroll coverage for document mode), and runs the full `scripts/gate.sh`.

## Commits and final gates

- Branch: `design/docket-xg4.4`
- Base: `399c8339`
- Commits:
  - `9e83c924` — `design(docket-xg4.4): prototype single-row-breadcrumb document header`
  - `045789da` — `design(docket-xg4.4): prototype two-row-header document header`
  - `d7605045` — `design(docket-xg4.4): satisfy fmt and clippy on mockup branch`
- Passing HEAD: `d7605045`
- Recorded via `closeout.py gate docket-xg4.4` (`check_gate docket-xg4.4: ok`, `gates design/docket-xg4.4: ok`):
  1. `nice -n 19 env CARGO_BUILD_JOBS=4 /usr/sbin/mise exec -- cargo fmt --all --check` — pass
  2. `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --locked` — pass
  3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked capture_drawer_header_mockups` — pass (1 passed, 0 failed)
- Scratch windows / child terminals: none started.
