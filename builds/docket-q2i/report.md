# docket-q2i · Standalone work on the Board

**Recommend list.** Read the state and title together inside No epic. At 658 the seven-ticket list leaves about 70 px below the tile; individual tiles leave about 18 px below the link. Both keep four epics in place. Dropped clickable lane counts: the two titles would still be hidden until you opened something.

Mockups only. Throwaway commit `a3efd9e8082f463be8567e945fb248e99dd6d426` on `design/docket-q2i-board-standalone`. Do not merge.

## Design pack

Source: `docs/specs/docket.md` near decision 41, `crates/docket-window/src/{overview,board}.rs` at `d7c6b386`. Data: skipped, no table or column changes. State: skipped, no state table or event changes. Flows: skipped, both data and state skipped.

### UI and evidence

Folder: `~/dev/utils/docket-q2iround/.pi/design/docket-q2i/`. For each change below: `today/<change>.png` (before), `list/<change>.png` (add rows inside No epic), `tiles/<change>.png` (add a tile per ticket below the summary). Changes include width. Both proposals show up to three names, owner waits first, then **View all 7 in flight** for overflow. No in-flight work: keep today's summary. No new loading, error or partial-fetch states. Leave Done, Backlog and ordinary Ready tickets unnamed. Review shares the Ready count, so one review plus one ordinary ready ticket reads 2. The seven-ticket case has four building, two reviews and one owner wait.

#### two-658 · Both names without opening No epic
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/today/two-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/list/two-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/tiles/two-658.png?raw=true

#### two-1198 · State beside the name vs at the far right
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/today/two-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/list/two-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/tiles/two-1198.png?raw=true

#### seven-658 · Needs you first, three names and an overflow link
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/today/seven-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/list/seven-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/tiles/seven-658.png?raw=true

#### seven-1198 · Same cap, all 42 closures still a count
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/today/seven-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/list/seven-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/99b5bb3036144d44ac3dd2a96375028427e4dd19/docket-q2i/tiles/seven-1198.png?raw=true

### UX critique

- Major, fixed — density and affordance: at 658 the third tile pushed View all below the viewport. Reduced vertical padding to 4 px and the ID line to 14 px. The link now fits.
- Minor, open — composition and hierarchy: at 1198 the tile status sits across a long empty span from its title. Prefer the list's fixed 85 px leading state column. Tiles make individual targets clearer but resemble more epics.
- Typography and colour: no new issues observed. Board-sized titles and smaller blue IDs; Building and In review reuse lane colours, Needs you uses the owner token. Words carry state without colour. Brand lens skipped: no mood, voice or tokens document. No multi-step interaction in this round.

## Verification and review notes

- `cargo test -p docket-window --locked --lib capture_standalone -- --ignored` with Q2I_OUT set: 1 passed, 0 failed, 628 filtered. Real `Request::Shot` windows, 12 PNGs at 658×800 and 1198×800. ImageMagick pixel signatures matched today's top 480/420 px respectively across both options for each fixture. All 12 local files matched the pinned pr-assets blobs byte for byte. `docket check` in main: valid, no errors; existing closed-children and claimed-without-running warnings. No other gate requested. No terminals launched or scratch windows left.
- **Standards:** reviewed `d7c6b386...a3efd9e8`. No blocking findings. Test-only hook, static data, no transitions or lint exceptions. Minor: `board/standalone.rs:1` documents staged labels; discard the fixture rather than carrying mock strings into production.
- **Spec:** ready for choice. No open visual requirement gaps for the requested cases. Fixed overflow above. No Graph, List, far-specific or spec changes. **Risk:** no persistent, wire, API, shared config or concurrency change. The test selector is thread-local.
- **Not verified / remaining:** state labels are staged over fixture counts, not live review or owner records. Links, keyboard access, real status detection and far rendering are not implemented or tested. After the owner picks, update the No epic rule and build the chosen version once in the shared overview.
