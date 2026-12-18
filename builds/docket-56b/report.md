# Report: docket-56b (Design round — mockups only)

## What changed

- Produced whole-window Rail kit mockups (14 PNGs total, ≤ 16) via `Request::Shot` at 658px and 1198px widths in dark and light themes, comparing **Today**, **Option A (`paste-only`)**, and **Option B (`full-edit`)**.
- Wrote the design pack at `~/dev/utils/docket/builds/docket-56b/design-pack.md` covering Data (skipped), State (Now from `crates/docket-window/src/menu.rs` at `7c5c9450` + Proposed disabled-row/editor-target delta), Flows, UI states/copy (`ui-patterns`), and visual/heuristic critique (`ux-critique`).
- Committed throwaway `#[cfg(test)]`-gated mockup harness on `design/docket-56b-paste-menu` (`2e1f267dd270dbde6149d4950fc20c96f11dffa6`). No product code kept from this round; no Try it.
- Coordinator published images to `pr-assets` at `2ff3da3b86c3fbae2cc31b90818aafd2a2646496` and filed owner question `docket-q-e9c565608e7e92c7`.

## Options and recommendation

- **Today (`current`)**:
  - Right-click inside an answer box on a question without evidence does nothing.
  - Empirical finding for the implementation round: on a question card *with* evidence, right-clicking inside the answer box today falls through to `Subject::Question` and opens `Open <evidence>`. In the real build, `Subject::Editor` must take precedence over enclosing card spots in `Shell::menu_press` (just like `Subject::Selection`).
  - Existing selected-text menu on read-only prose shows `Copy` with `Ctrl+C` hint in the Rail kit style.
- **Option A — Paste only (`paste-only`)**:
  - Single-row Rail kit menu: `Paste` (`Icon::Clipboard`, `Ctrl+V`).
  - Enabled and highlighted when clipboard has text; disabled (`opacity(0.45)`, `cursor_default()`, no highlight) when clipboard is empty.
- **Option B — Full edit set (`full-edit`) — Recommended**:
  - Four-row Rail kit menu with a 1px `t.border` hairline divider before `Select All`: `Cut` (`Ctrl+X`), `Copy` (`Ctrl+C`), `Paste` (`Ctrl+V`), divider, `Select All` (`Ctrl+A`).
  - `Cut` and `Copy` are disabled when nothing is selected; `Paste` is disabled when clipboard is empty; `Select All` is disabled when the field is empty.
  - Highlights the first enabled action on open (so in the primary caret-only + clipboard-ready flow, `Paste` is highlighted immediately).
  - **Why Option B**: Matches standard desktop text-field muscle memory and avoids the inconsistency of having `Copy` on read-only prose while hiding it in editable fields. `Editor` already implements `Cut`, `Copy`, `Paste`, and `Select All` shortcuts in `crates/docket-window/src/editor.rs`.

## Evidence

- Worktree image folder: `~/dev/utils/docket-pastemenu/.pi/design/docket-56b`
- Published `pr-assets` commit: `2ff3da3b86c3fbae2cc31b90818aafd2a2646496`
- Filed question: `docket-q-e9c565608e7e92c7`

### Option → change mapping

| Option | Local folder | Published `pr-assets` filename | States covered |
|---|---|---|---|
| Today | `today/` | `current.png` | `ready-dark-1198` (answer box, nothing happens), `selected-dark-1198` (existing selected-text `Copy` menu) |
| Option A: Paste only | `option-a-paste-only/` | `paste-only.png` | `ready-dark-1198`, `ready-light-1198`, `ready-dark-658`, `empty-dark-1198`, `empty-light-658` |
| Option B: Full edit set | `option-b-full-edit/` | `full-edit.png` | `ready-dark-1198`, `ready-light-1198`, `ready-dark-658`, `selected-dark-1198`, `selected-light-658`, `empty-dark-1198`, `empty-light-658` |

### Pinned image URLs

Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-dark-1198/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/selected-dark-1198/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-dark-1198/paste-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-light-1198/paste-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-dark-658/paste-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/empty-dark-1198/paste-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/empty-light-658/paste-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-dark-1198/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-light-1198/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/ready-dark-658/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/selected-dark-1198/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/selected-light-658/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/empty-dark-1198/full-edit.png?raw=true
Image: https://github.com/rpmessner/docket/blob/2ff3da3b86c3fbae2cc31b90818aafd2a2646496/docket-56b/empty-light-658/full-edit.png?raw=true

## Review notes (against `7c5c9450d97f17372f8ccf8cbabefc59e30115af`)

- **Standards**:
  - *Fixed (Important)*: `Icon::Clipboard` and `Icon::Scissors` initially lacked `#[cfg(test)]` guards and triggered `dead_code` warnings under `CARGO_BUILD_WARNINGS=deny cargo check -p docket-window`. Extended `icons!` macro to accept per-variant attributes and gated both mockup icons behind `#[cfg(test)]`.
  - *Open*: None. `cargo fmt --all --check` and `CARGO_BUILD_WARNINGS=deny cargo check -p docket-window --locked` pass cleanly.
- **Spec (`docket-56b` design round)**:
  - *Fixed*: Adjusted `today/answer-box-dark-1198.png` so the baseline answer-box shot demonstrates the "nothing happens" state cleanly, while documenting the empirically discovered evidence-leak behavior (`Subject::Question` menu opening on right-click inside an answer box when evidence is present) in `design-pack.md` for the implementation round.
  - *Open*: None. Both required options, empty-clipboard states, selection states, 658 & 1198 widths, and dark & light themes are captured within the 16-picture cap (14 PNGs).
- **Risk**:
  - No persistence, wire format, public API, shared config, or concurrency changes. All mockup code is `#[cfg(test)]`-only on a throwaway design branch.

## Remaining work

- Owner selects Option A (`paste-only`) or Option B (`full-edit`) on `docket-q-e9c565608e7e92c7`.
- Implementation round builds the chosen option on a fresh branch, including `Subject::Editor` precedence over enclosing cards and `KeyMap::current(cx)` platform shortcut labels (`Ctrl+*` vs `⌘*`).

## Commit and gates

- Branch: `design/docket-56b-paste-menu`
- Passing HEAD: `2e1f267dd270dbde6149d4950fc20c96f11dffa6`
- Recorded gates (`closeout.py gate docket-56b`):
  1. `/usr/sbin/mise exec -- cargo fmt --all --check`
  2. `CARGO_BUILD_WARNINGS=deny CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo check -p docket-window --locked`
  3. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked menu`
- Result: `check_gate docket-56b: ok`, `gates design/docket-56b-paste-menu: ok` (25/25 menu tests + mockup capture test passed).
- Child terminals started: none.
