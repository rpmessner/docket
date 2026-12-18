# Report: docket-xg4.4 · Document drawer header matches ticket reader

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 78f4ab03b9af6568ac60d5d73209c86db452a6d8

## What changed
- `crates/docket-window/src/view/panes.rs` (`Shell::panes`): included `self.screen.document()` in `bookends` (`layout.reading() && self.repo().is_some()`) so the Decisions tab bar (`1198` split) and Tickets sub-tab bar (`658` narrow) hide while reading a document, matching the ticket reader.
- `crates/docket-window/src/drawer.rs`:
  - Extracted `Shell::document_bar` and unified `Shell::reader_bar` so document mode renders the owner-picked **Single row** sticky top header (`t.surface`, `border_b_2` switching `t.muted` → `t.accent` on scroll, `crate::hit!("reader header")`): `[<]` (`kit::icon_button`, `32px`, `"Back to ticket"`) grouped tightly (`gap_0`) with clickable `<ticket-id>` (`t.accent`, hover underline, triggers `Event::Back`), `/` (`t.muted`), `<doc-name>` (`t.foreground`, semibold, truncates with full-name tooltip, `Role::Heading`, `crate::hit!("document name")`), and shared top-right `[×]` (`kit::icon_button`, `66px`, `"Close"`, matching the ticket reader's exact coordinates).
  - Updated `Shell::ticket_reading` to remove the bottom `"document dock"` and document-specific panel overrides so documents share `t.chrome`, the sticky top `reader_bar`, `reader viewport` (`mx(reader_gutter).my_3().overflow_hidden()`), and `px(reader_gutter).pt_2()` on the `reader error` banner.
  - Updated `Shell::details` and `Shell::markdown_body` to drop the duplicate in-body filename heading and extra horizontal rule when reading a document.
- `crates/docket-window/src/view.rs`: updated the `document-focus` comment to refer to the document header rather than the removed document dock.
- `crates/docket-window/src/input_tests/dock.rs`:
  - Updated `dock_contains_caption_and_tools` to assert `"reader header"` sits at the top of `"reader panel"` above `"reader viewport"`, contains `Back to ticket` → `document ticket` → `document name` → `Close` in order within the header bounds, and `"document dock"` is absent across `(658, false)`, `(1198, false)`, and `(1198, true)`.
  - Added `document_header_bookends_scroll_and_back_navigation` verifying identical header and `Close` bounds between ticket and document views, tab-bar hiding (`List` hidden at `658`, preserved on left split pane at `1198`; `Questions` hidden at both), real rendered border pixel transition (`theme.muted` → `theme.accent` on scroll with `theme.chrome` gutter below), breadcrumb ticket-ID click and Back arrow return, and long-filename ellipsis truncation without colliding with `Close`.
  - Added `missing_document_keeps_top_header_controls` verifying a missing/removed document keeps the sticky top header with `Back to ticket`, `document name`, and `Close` reachable.
  - Added `capture_document_header_evidence` (gated on `DOCKET_XG4_4_SHOTS` / `DOCKET_XG4_4_SUFFIX`, with `.pinned()` explicit appearance) using the made-up `alpha` / `docket-dnc.37.17` / `brief.md` fixture matching `docket-q-847b0d2128714e91`.
- `crates/docket-window/src/input_tests/scroll_padding.rs`: updated `reader_and_document_scroll_clear_fixed_bottom_bars` (added by `docket-xg4.2`) for the removed `"document dock"` so build documents and linked evidence documents verify `!s.visible("document dock")` and bottom scroll padding (`MIN_BOTTOM_PAD`) inside `"reader viewport"` above `"reader panel"` bottom.

## Evidence
- **TDD RED → GREEN:**
  - Before editing `panes.rs` and `drawer.rs`, running `cargo test --locked -p docket-window --lib input_tests::dock::` failed 3 of 8 tests (`dock_contains_caption_and_tools`, `document_header_bookends_scroll_and_back_navigation`, `missing_document_keeps_top_header_controls`) on `missing reader header` (with `"document dock"` still present at `y: 729px` and stale tabs visible).
  - After implementing the single-row top header and updating `scroll_padding.rs`, all 8 `input_tests::dock`, 3 `input_tests::scroll_padding`, 15 `input_tests::reader_park`, and `drawer::tests::sections_sort_open_first_and_restrict_document_paths` passed with 0 failures, followed by the full workspace `scripts/gate.sh`.
- **Whole-window `Request::Shot` captures (made-up data, `~/dev/utils/docket/builds/docket-xg4.4/evidence/`):**
  - Manifest: `~/dev/utils/docket/builds/docket-xg4.4/evidence/manifest.json`
  - Before (`20a275bb2f500a0759ac8e7eacf4417d186e349e`):
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/1198-dark-before.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/1198-light-before.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/658-dark-before.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/658-light-before.png`
  - After (`78f4ab03b9af6568ac60d5d73209c86db452a6d8`):
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/1198-dark-after.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/1198-light-after.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/658-dark-after.png`
    - `~/dev/utils/docket/builds/docket-xg4.4/evidence/658-light-after.png`
- Visual inspection of the captures confirms all four After PNGs match the owner-picked **Single row** pictures (`docket-q-847b0d2128714e91`, `06e23f622417d894d38db30c064c580f3616f2e3`): stale tab bars and floating bottom dock are gone, `< docket-dnc.37.17 / brief.md` + `×` sit in one top header row, and document prose begins directly below with no duplicate filename heading or extra rule.

## Review findings (in-session `code-review` against `f6b8c4e641655e3f460219efac7112562e2883a9` and post-merge against `20a275bb2f500a0759ac8e7eacf4417d186e349e`)
- **Standards:**
  - *Fixed:* Deduplicated the identical `close-ticket` `kit::icon_button` across `document_bar` and `reader_bar` in `drawer.rs` so `Close` is constructed once at the end of `reader_bar`.
  - *Fixed:* Moved the ticket `title` `div` allocation inside the `else` branch of `details` in `drawer.rs` so it is not allocated on the document path.
  - *Fixed:* Removed three narration comments in `input_tests/dock.rs` and unnecessary path qualifications; ran `cargo fmt --all`.
  - *Fixed:* Pinned explicit theme appearance (`.pinned()`) in `evidence_fixture` after merging `docket-lqi.32`, and updated `scroll_padding.rs` after merging `docket-xg4.2`.
  - *Open:* None. Navigation remains on the existing `navigation.rs` FSM; `scripts/guard-text.sh` clean with 0 expectations.
- **Spec (`docket-xg4.4`, `docket-q-847b0d2128714e91` picked "Single row", `docs/specs/visual-system.md`):**
  - *Verified:* Single-row top header matches ticket reader height and `Close` position; Decisions / Tickets sub-tab bars hide per layout; bottom dock, duplicate filename heading, and extra rule removed; Back and Close go through `kit::icon_button`, clickable ticket ID uses `t.accent`.
  - *Declined to judge / out of scope:* Ticket-ID monospace unification across `reader-number` and `document-ticket` is left to `docket-xg4.15` so this change matches the owner-picked pictures verbatim; scrollbar thumb visibility is tracked under F7; `evidence.rs::render_page` in-body page title is shared with step documents and question previews.
  - *Open:* None.
- **Risk (persistence, wire formats, public APIs, shared config, concurrency):**
  - Presentation-only change in `docket-window` and its tests; no persistence, wire format, public API, shared config, or concurrency changes.
  - Safety fact: all document/ticket navigation, keyboard focus reclamation (`Tab`/`Enter`/`Escape`), minimum-width split layout, bottom scroll padding, and ticket reader bookends continue through existing `Event` transitions and hit targets — verified by `input_tests::dock`, `input_tests::scroll_padding`, `input_tests::reader_park`, and the full workspace `scripts/gate.sh`.
  - *Open:* None.

## Remaining work
None.

## Commits
- Branch: `feat/docket-xg4.4-drawer-row`
- Commits (first-parent from base `f6b8c4e641655e3f460219efac7112562e2883a9`):
  - `458a0da8eca87edaceeea05c016fb7133be6ffe0` — `fix(docket-xg4.4): match document drawer header to ticket reader`
  - `f8e7db4f38bb3918a6708dcac9f13334ef2c5b21` — `Merge commit 'f7692f28ed7702ca42f2937df416f2277e40e963' into feat/docket-xg4.4-drawer-row`
  - `df26b6533b9ae478929a47a3639ddb2733560e07` — `test(docket-xg4.4): pin explicit appearance in evidence fixture`
  - `502607abc9b1e8b78755740c41c0307e3f1333a8` — `Merge commit '6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7' into feat/docket-xg4.4-drawer-row`
  - `f1b89f18d79c3670958e091ded8a289c04f1ded9` — `test(docket-xg4.4): update scroll_padding for top document header`
  - `e08c870997970ef62951aa1258b4135802c391ef` — `Merge commit '54adad05470b9bf8a75dc2da3906713f704bea64' into feat/docket-xg4.4-drawer-row`
  - `78f4ab03b9af6568ac60d5d73209c86db452a6d8` — `Merge commit '20a275bb2f500a0759ac8e7eacf4417d186e349e' into feat/docket-xg4.4-drawer-row`
- Passing HEAD: `78f4ab03b9af6568ac60d5d73209c86db452a6d8`

## Final gate
Recorded at passing HEAD `78f4ab03b9af6568ac60d5d73209c86db452a6d8` (base `20a275bb2f500a0759ac8e7eacf4417d186e349e`) under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` via:
```sh
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock bash -lc 'cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.4 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"'
```
- Command list: `['nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh']`
- Exit code: `0`
- Output:
  - `check_gate docket-xg4.4: ok`
  - `gates feat/docket-xg4.4-drawer-row: ok`

## Try it
Native GPUI window — no browser preview, service unit, owner, URL, database, walkthrough JSON, or video. No scratch windows or child terminals were started.

To reproduce the four `After` captures from `~/dev/utils/docket-drawerrow`:
```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_XG4_4_SHOTS="$out" DOCKET_XG4_4_SUFFIX=after /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib capture_document_header_evidence
printf '%s\n' "$out"/*.png
```
Open `1198-dark-after.png`, `1198-light-after.png`, `658-dark-after.png`, or `658-light-after.png`: the document drawer renders the single-row top header (`< docket-dnc.37.17 / brief.md` + `×`) with the tab bar hidden and the old bottom dock removed.
