# Review: docket-dnc.19 (coordinator)

Gate re-run on 5572090: passes. `cargo tree -p docket-cli --no-default-features` lists no gpui crate; that binary's `docket ui` exits 2 with rebuild guidance. No protected file changed; the `[profile.dev]` line is the one Ryan approved on 2026-12-13.

Standards, Spec, Risk: no Critical or Important findings.

Minor, open: the `ui` help line still says "dashboard"; the screen is the board.

## sccache, measured after the build reported

Ryan installed sccache 0.19.0; the user-level Cargo config now sets `rustc-wrapper = "sccache"` (dotfiles `task rust:cache`). Two cold workspace builds of main in two separate folders, one run each: 30.2 s (empty cache), then 20.4 s. 318 cache hits of 834 compile requests across both. Mold was dropped: this toolchain links with rust-lld by default.
