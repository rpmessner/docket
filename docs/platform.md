# Docket's platform boundary

`docket-platform` serves four callers: core finds the legacy registry, the CLI finds a window, wire frames its messages and the window serves them. Putting this in the window would make headless builds depend on it. Core needs only the dependency-free path functions. CLI and wire enable `client` for Unix control connections, local date and private PNG files. Only the window enables `window` (GPUI, async I/O and rustix). Policy such as which evidence is safe to launch, which directories to watch, journal rotation and snapshot restoration stays with the caller. `docket_platform::notify` sends normal-urgency desktop notices via the existing `notify-rust` session bus backend on Linux. The window deduplicates by key and sends on a background worker. A macOS backend can replace the unsupported fallback without changing that policy.

## First macOS window

Build from the checkout with Rust stable, full Xcode and the Metal toolchain. Check `xcodebuild -version`, `xcrun --sdk macosx --show-sdk-path`, `xcrun --sdk macosx metal --version` and `xcrun --sdk macosx --find metallib` first. GPUI 0.3.0 builds its shader library on an Apple host. A Linux cross-check alone cannot produce it.

Run `cargo run --locked -p docket-cli -- ui` with a local checkout listed in `repos` in `$XDG_CONFIG_HOME/docket/config.toml` (default `~/.config/docket/config.toml`). Git is required, Herdr is not. Select the repo and open a ticket in List. Close the window to exit. GPUI asks AppKit to terminate, so window-open failures must be printed before quitting.

The Mac build selects GPUI's native backend without Wayland or notify-rust. It reloads local changes with FSEvents. Desktop notifications return `Unsupported`. Selecting text leaves the clipboard alone; explicit copy and paste still use GPUI. A second launch reports an open or opening window. There is no app bundle or native focus yet. The [macOS spec](specs/macos.md) tracks the remaining checks.

On macOS, `open_beneath` pins the supplied root and opens one name at a time with `openat`, no-follow and nonblocking flags. Each intermediate descriptor must be a directory. Only a regular file descriptor is returned for reading. `metadata_beneath` also recognizes directories for evidence routing. Linux keeps `openat2`. Neither backend chooses which files or URLs to launch.

## Tracing page gestures on macOS

Run `DOCKET_TRACE_GESTURES=1 cargo run --locked -p docket-cli -- ui` from the checkout. Window stderr lines beginning `docket gesture:` show elapsed milliseconds, navigation button downs and ups, scroll phases and deltas, pinches and pointer positions. The `enabled` line confirms tracing even if a gesture delivers nothing. Compare completed and cancelled swipes with **Swipe between pages** on and off, then compare a Graph pan and a mouse side button.

This is a GPUI trace, not raw AppKit input. In `gpui_platform_macos` 0.3.0 `src/events.rs:224–248`, an ended horizontal `Swipe` becomes a single `Navigate` down. Mouse buttons 3 and 4 can produce identical downs followed by ups. Scroll alone never drives history: lines 269–296 lose cancellation and momentum distinctions. If two-finger input produces only scroll, GPUI does not expose the original event for [AppKit swipe tracking](https://developer.apple.com/documentation/appkit/nsevent/isswipetrackingfromscrolleventsenabled). See [M11](specs/macos.md) before changing routing.

## User directories

Both builds use `docket/` under absolute `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME`, defaulting to `~/.config`, `~/.local/share` and `~/.local/state`. Requests and watched pull approvals stay in data, not temporary storage. The project registry is `projects.toml` and `projects.local.toml` in `DOCKET_CONFIG_DIR`, else beside `config.toml`. Only when neither exists does docket read foreman's `foreman.toml` and `foreman.local.toml` from `FOREMAN_CONFIG_DIR` or `~/.config/foreman`, printing once where to copy them; it never writes there.

Control uses `$XDG_RUNTIME_DIR/docket`. Linux still requires an absolute override. On macOS only, when the variable is absent, both launch paths use `docket` under `/usr/bin/getconf DARWIN_USER_TEMP_DIR`. Apple documents [this per-user temporary directory](https://github.com/apple-oss-distributions/Libc/blob/main/gen/confstr.3) as private (0700). Unlike `TMPDIR`, the lookup does not depend on shell exports. The system may remove idle temporary files.

On macOS, use a short absolute runtime path without `..` or symlinks (system `/var` and `/tmp` aliases are allowed as ancestors). Both the root and its `docket` directory must belong to the effective user and have mode 0700. Docket refuses unsafe paths and reserves room for a ten-digit PID and `.sock` within Darwin's 104-byte socket address field. It never retries an invalid override in another directory.

## Window control

`docket ui` takes an exclusive lock on the runtime directory before looking for a window. The process keeps it while running. A crash releases the lock without leaving a claim file. Discovery ignores symlinks and refused connections. If several sockets answer, select one with `DOCKET_WINDOW_PID` for `ui state`, `ui send` or `ui events`. Use separate `XDG_STATE_HOME` directories as well as separate runtimes to isolate event histories.

Each connection carries one request and reply. Partial transfers share a 10-second read deadline and a 5-second write deadline. On Darwin, [`sosetoptlock`](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/uipc_socket.c) returns `EINVAL` after shutdown. When that happens setting the read timeout, drain the queued reply and EOF in nonblocking mode. JSON headers including the newline fit in 16 KiB. The CLI accepts at most two 4 MiB journal segments per events reply and 256 MiB per PNG.

## Local file changes

Each snapshot arms `Watch` before reading. Linux uses inotify. On macOS, `notify` restarts a stream when adding paths, so the backend keeps existing streams running and adds a stream only for a tree not already covered. It includes the parent to catch directory replacement and filters events to registered directories and their immediate children. For missing directories it registers the nearest existing ancestor.

An edit, rename or dropped batch wakes the window for a full reread with fresh watches. Events arriving during a read coalesce into one pending refresh. Watch errors appear as notices without discarding readable tickets. `cargo test --locked -p docket-platform --features window` exercises the boundary. On macOS it also reports edit-to-reread times and one minute of idle wakes, CPU and resident memory in an isolated test process, not a rendered window. These idle numbers are diagnostic: FSEvents can deliver setup events after registration. A separate test feeds unrelated paths directly to the watcher and checks for zero wakes, then one wake for a burst of matching edits.

## Inventory before the move

Locations are pinned to `0c97dcb` under `crates/docket-<crate>/src/` so they remain searchable with `git show` after moves. Unix means shared with macOS, not portable to every Rust target.

| Interface | Original calls and Linux behaviour | macOS needs |
|---|---|---|
| Watch | window/watch.rs:4,10,26,35 Linux inotify via rustix, nonblocking fd, nearest existing ancestor, wake on edit or replacement | Replace with a directory watcher (e.g. kqueue); preserve arming before reads, missing directories and rename wakeups. |
| Open beneath repo | window/drawer.rs:32–42, evidence.rs:50,96 Linux openat2, beneath root without symlinks, nonblocking | Implement equivalent race-safe descriptor-relative traversal; don't substitute a path check followed by open. |
| Watched approvals | `docket_platform::data_dir()` uses absolute XDG_DATA_HOME or ~/.local/share, then docket/. | Keep durable records separate from caches and shared by CLI and window. |
| Config and registry | window/lib.rs:283 absolute XDG_CONFIG_HOME or ~/.config; core/config.rs registry: DOCKET_CONFIG_DIR or the config folder, falling back to FOREMAN_CONFIG_DIR or ~/.config/foreman. Portable home lookup for `~`: core/config.rs:51, window/model.rs:127. | Choose a user config location, retain overrides and legacy lookup. |
| Journal | window/journal.rs:35 XDG_STATE_HOME or ~/.local/state; :26,108,118 Unix 0600, no-follow and inode cursor; :50 portable file lock | Choose persistent state directory; verify no-follow, locking and identity across rotation. |
| Theme source | Linux watches Omarchy colors.toml under the same state base, with a dark fallback. | macOS reads GPUI’s effective window appearance on each render and refreshes on changes. No palette file lookup or watch. |
| Control endpoint | wire/lib.rs:173 absolute XDG_RUNTIME_DIR/docket; window/server.rs:14–45 Unix PID socket, stale cleanup, 0700 directory, 0600 socket and async accept; cli/ui.rs:11–46 discovery, PID selection and connect; wire/lib.rs:184–200 Unix stream with read/write deadlines | Pick a short private per-user runtime path shared by GUI and shell. Verify Unix socket permissions, timeouts and cleanup. |
| Desktop open | window/evidence.rs:137–140 GPUI system path or URL dispatch (portable API) | Verify GPUI launches the default app and browser. |
| Clipboard | window/editor.rs:86,96 GPUI paste item and copy selected text (portable API) | Verify native pasteboard formats and Command versus Control keybindings. |
| Application and capture | `desktop.rs` selects GPUI and its headless renderer. `headless_frame` reads an existing headless window to preserve hover and keyboard focus; `capture_with_renderer` opens a fresh window for a snapshot. `window/shot.rs` restores the view. `save_capture` creates new 0600 files only. | `cargo test --locked -p docket-window -p docket-platform offscreen_fixture` checks 1x and 2x offscreen PNGs, renderer failures and private output. Only owner screenshots show the native window. |
| Local note date | cli/doc.rs:9 Unix `date +%F` | Verify BSD date, timezone and PATH. |

Only `x86_64-unknown-linux-gnu` was installed. No Apple target was compiled. Two source-level blockers for the window are confirmed: rustix `src/fs/mod.rs:35–36,49–50,115–116` gates inotify and openat2 on `linux_raw_dep`. XDG and Omarchy are runtime assumptions, not compiler errors. No claim about further compiler or linker failures.

## Jev's 1Password key

On Linux, `[jev].key_ref` uses `keyctl` from keyutils to cache the key in the user-default session keyring (`@us`). Shells and builds under the same UID share an entry. It expires eight hours after the successful read, not eight hours after last use. The kernel does not clear `@us` on screen lock or guarantee clearing it on logout.

If `keyctl` or the keyring is unavailable, or on macOS, successful reads are cached only in the current docket process. A failed 1Password read is never cached. HTTP 401 or 403 drops the rejected cached key, without changing `[jev].key_file`. Only the reference's SHA-256 digest names the entry; the key goes to `keyctl` and `curl` over private pipes.

## Tool integrations, not platform backends

- core/forge.rs describes `gh` requests, errors, URL validation and links. The CLI and window use platform/checkout.rs for remote discovery and bounded execution; core/herdr.rs:74–79 owns `hc` (terminal address input in core/question/delivery.rs:63). Both need the tool on PATH and its normal session or credentials on either OS.
- `hyprctl` is Linux/Hyprland-only. No Rust caller: AGENTS.md:58,65 owns the scratch-window procedure. Replace that procedure for macOS.
- Portable Git subprocesses: core/repository.rs:86 (root), repository/write.rs:94 (Git directory), config.rs:114 (discovery), check.rs:60,143 (staged paths and hook), ages.rs:102 (history). Keep Git available on PATH.

Jiff's system timezone (core/status.rs:42) and getrandom (core/repository/write.rs:50, question/store.rs:152) already have portable APIs. They need no docket-specific backend. GPUI owns the window lifecycle and input events.

`cargo test -p docket-platform --test boundary` scans production Rust under sibling `src/` trees for named platform APIs. It is a lexical check, not name resolution. Test fixtures and CLI help references to XDG defaults aren't platform calls. Unix fixture setup includes window/{control.rs:571,drawer.rs:432,evidence.rs:345,389,pulls/tests.rs:5}, and cli/tests/{questions.rs:115,279,help.rs:108,graph.rs:33,97,documents.rs:133}. Headless GPUI tests use window/{input_tests.rs:52,editor.rs:295,control.rs:527}. Test runners and mock commands are not runtime backends.
