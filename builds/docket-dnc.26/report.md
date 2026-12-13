# docket-dnc.26 — Open evidence in place

Branch `feat/docket-dnc.26-open-evidence` against `8806e8ad90010d2e6e2a9751cf9515d01082a684`. Clean worktree, hooks passed; no push, PR, merge or real answers.

- `f8e2cdd83d16816850b9cfa1811a0e25e164a9a5` — guarded routing, prose links, modal, wire and GPUI tests
- `634f5e2d72d39a3390662dafdd1a428cb5ee44ff` — CLI navigation and help
- `b91e16c1bdf13e65d0084e1aaf151429aef9bffe` — preserve navigation refusals for hidden documents

## Routing

Questions use the question store's main checkout. Ticket drawers use the selected repo. Cards, drawer lists, Markdown links (including image links), and bare path tokens in asks and prose use the same routing. Relative links look beside the document first; ticket links also support build names. Bare paths are whitespace-delimited; use Markdown links for paths with spaces.

| Target | Result |
|---|---|
| Ticket ID, .md, .markdown | Drawer, Back to originating ticket or question |
| Directory | Drawer listing readable immediate files only, index.html first, then lexical order |
| PNG, JPG/JPEG, GIF, WebP, self-contained SVG | In-window gallery; desktop handoff via Open in image viewer |
| HTML and other local files | GPUI 0.3 `open_with_system` (Linux passes a path argument to xdg-open); HTML follows desktop browser association |
| HTTP(S) | GPUI `open_url` |
| Missing, unreadable, outside, non-regular or unsupported URL | Inline error; no launch |

`DOCKET_NO_EXTERNAL_OPEN=1` or unit tests record the last destination as `recorded_open` in state instead of launching. `viewer` is the current repo-relative image path when open. `ui send evidence ID N` is still one-based. `ui send viewer next|previous|close` works while modal; other sends are refused.

## Viewer state table

| State | Event | Result |
|---|---|---|
| Closed | Open | Fit at selected index |
| Fit / Zoomed | Next / Previous | Wrap within source images, reset zoom and pan |
| Fit / Zoomed | Enlarge | Zoomed, capped at 8× |
| Zoomed | Reduce | Smaller zoom, or Reset to Fit at 1× |
| Zoomed | Pan | Move by drag delta |
| Fit / Zoomed | Reset / Close | Fit centered / Closed |

Other pairs are refused. Wheel and +/− zoom; horizontal arrows navigate; Esc or outside click closes. Narrow layouts put the caption on its own line after the first capture showed truncation.

## Verification and review

- Standards: `viewer.rs` uses `docket_fsm::machine!`, effects outside `step`, `TABLE` tests. No new dependencies, protected changes or lint exceptions. Merge watch: dnc.25 also touches `questions.rs`, `questions/cards.rs` and possibly `input_tests.rs`; retain card-local `file_error` and external launch alongside answer feedback.
- Spec: GPUI dispatch clicked the ask-only HTML path, a relative Markdown link, viewer controls, wheel, outside and Esc. Scratch window captured the actual overlay, next image, drawer and question. Desktop launches were deliberately suppressed; actual browser/default viewer and Ryan's triage acceptance remain for Ryan. No live questions driven.
- Risk: `evidence.rs:26,93,135` canonicalizes and checks component containment, then reopens beneath the root with `openat2` and no symlinks. Gitignored files work. GPUI's default SVG resolver can load referenced files, so compressed SVG and SVG containing `href` are refused rather than decoded (conservative limitation, even for internal references). The OS opener takes a canonical pathname, not a pinned descriptor; a concurrent replacement after handoff remains a desktop boundary. Review found a hidden-document send could bypass a navigation refusal; reproduced, fixed and regression-tested at `control.rs:401`. Wire additions are optional; boxing the state leaves its JSON shape unchanged.
- Proof: `routes_only_readable_repo_files_and_web_links`, `svg_cannot_ask_the_decoder_to_load_another_file`, `folder_lists_direct_files_index_first_and_does_not_follow_escapes` and `hidden_document_command_cannot_open_an_external_file` all passed. `docket check` valid; `git diff 8806e8ad...HEAD --check` clean. Final `DOCKET_NO_EXTERNAL_OPEN=1 scripts/gate.sh` exit 0, 40 window tests passed. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (138 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.234s

OK
```

Captures under `builds/docket-dnc.26/evidence/`: `questions.png`, `viewer.png`, `next.png`, `folder.png`, `markdown.png`. Scratch repo `mockups`, isolated runtime `/tmp/evidence-26.goL6Q1/run`, state and config; final captures from PID 2460201 on DP-2. Closed scratch windows. Verified with `hyprctl clients -j` and each docket PID's runtime directory before reporting: `scratch matches []`.

## Try it

From the feature checkout, run `cargo run -p docket-cli --locked -- ui` with your usual config. In Questions, find `docket-q-64c48439978f6059` and click `builds/docket-dnc.24/evidence/index.html` in the ask. The browser should open the three mock-ups without changing the question. In a question or drawer with multiple pictures, open one, wheel up, drag, press Right, then Esc. The next image should refit and Esc should leave you where you started. No answer needed.
