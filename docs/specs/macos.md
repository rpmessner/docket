# The docket window on macOS

This spec for docket-lqi extends the [main spec](docket.md). It describes a
local window, not a new way to reach [remote machines](remote.md).

## Goal

Sit down at a Mac, open docket and read the same local tickets the CLI sees.
Use the same window and decision rules as on Linux, even without Herdr.
There is no second UI, new service, record migration or remote protocol.

## Owner decisions

| Answer | Decision | Reason |
| --- | --- | --- |
| docket-q-3f170e5d4bdc44ac | Use the same XDG folders as Linux, with a private Darwin runtime fallback (M3). | The installed CLI must still see approvals and requests. |
| docket-q-5078b7716b2d5ef0 | Start with `docket ui` in the terminal. Later install a local Docket.app for the Dock and notifications (M5). | A bundle gives Notification Center a stable identity. |
| docket-q-adae7de3ba787d8b | Use Command for editing, copy, history, close and quit (M10). | Leave Option-arrows for text. |
| docket-q-bf2aaa3c4a54e7fe | The owner takes Mac screenshots by hand when asked (M15). | Builds must leave the desktop alone. |
| docket-q-3cd0dc60a1ba1875 | Hosted PR checks superseded by docket-lqi.27: run builds and display-free tests on work_mac (M16). | Catch compile failures before an interactive trial. |

## Requirements and checks

**Host** means no Mac needed. **Darwin** needs macOS but no interactive desktop.
**Mac** means the owner performs the check on a real Mac. Builds never open or
capture a window on macOS, even for the first trial. Use disposable repos and
isolated user directories for writes. Never exercise owner actions on live
records. Record test results, not machine details.

### First window

M1. Keep one `docket-window`. Put OS calls, target selection and native event
translation in `docket-platform`, as in the [platform inventory](../platform.md).
Core needs only paths. CLI and wire use `client`. Only `window` pulls in GPUI.
Keep `window` on by default and Wayland and notify-rust on Linux. Do not weaken
the boundary test, lint floor or unsafe-code ban to add a backend.

Verify (Host): run the Linux gate including `boundary`. Inspect the locked
feature trees for Linux and Darwin. Neither CLI-only tree may pull in GPUI.
Verify (Darwin): build `docket-cli --locked` with default features and again
with `--no-default-features` in separate outputs. Run `show` with both.

M2. First trial: build from source and run `docket ui` from a terminal outside
the checkout, with one owner-listed local repo. No installer, `hc`, shell
customization or app bundle required. Open the List and read a ticket. Closing
the last window exits. A failed open must report the cause, not hang.

The lock pins GPUI and its platform crates to 0.3.0. The registry source selects
`MacPlatform` in `gpui_platform`; `gpui_platform_apple` builds shaders via
`xcrun metal` and `metallib` unless `runtime_shaders` is enabled. Check the
selected SDK and both tools before the default build. Record the working Rust,
Xcode and Metal tool versions. Do not infer a minimum OS from shader flags.

For this trial only, report watching as unavailable and refuse protected file
reads if M6 and M7 aren't ready. Linux `inotify` and `openat2` cannot compile
here. GPUI `App` also gates both primary-selection methods off on macOS. Omit
primary selection, not the ordinary clipboard. No fake successful operations.

Verify (Mac): run `cargo run --locked -p docket-cli -- ui` with Git available
and `hc` absent, using an isolated config listing a real repo. Compare a title,
ID and status to `docket show` in that repo. Relaunch the built binary outside
the repo. Confirm exit on close. This proves first paint, not desktop parity.

### Files, launch and control

M3. Paths. Share one resolver across GUI and CLI. Honor absolute
`XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME`, otherwise use
`~/.config`, `~/.local/share` and `~/.local/state` respectively. Under `docket/`
keep config.toml in config, requests and watched approvals in durable data,
and the interaction journal in state. Preserve `~` expansion and independent
`FOREMAN_CONFIG_DIR` or `~/.config/foreman` lookup. Leave Git records and
Git-common-dir steering where they are. Never rediscover approvals from cache.

Prefer an absolute `XDG_RUNTIME_DIR` for isolation. When unset on macOS, use the
OS per-user temporary directory, not a shell-only variable. Both launch paths
must resolve the same short private `docket` directory. Reject relative runtime
overrides, unsafe ownership or permissions, symlinks and overlong socket paths
with a diagnostic. Never truncate or fall back to a shared socket.

Verify (Host): table-test missing, relative and absolute values and legacy
lookup. Verify (Darwin): reuse CLI-created requests and approvals after restart;
compare clean and overridden environments, including long and unsafe roots.
Verify (Mac): discover the app from a fresh shell without XDG exports.

M4. Reuse the Unix control protocol. Keep the directory private (0700), the
PID socket 0600, async accept and bounded worker I/O (10 s read, 5 s write).
Ignore dead peers and symlinks. Require `DOCKET_WINDOW_PID` for ambiguity.
Clean up only the owned endpoint on exit or stale PID reuse. A bad request
must not stop the next client. Claim the runtime before binding so simultaneous
launches can't create two windows. Check the answering `State` PID before focus.

Verify (Darwin): race two claims before bind. Test missing, stale, mismatched,
multiple and selected peers, malformed frames, stalled clients and cleanup.
Verify (Mac): `docket ui state`, `ui send graph` and `ui events` address the
same window. Repeat with an isolated second runtime and check neither crosses.

M5. Launch. After M2, install the same executable in a local Docket.app with a
stable bundle identifier and a matching CLI entry. Finder and Dock open the UI
without a terminal. Preserve CLI verbs and help. No `.desktop` file, `hyprctl`,
login agent or public distribution. Separate launcher installation from window
reuse: today `launcher::SUPPORTED` gates both. `ui install-launcher` must either
install the managed app or explain the chosen install route. Never replace an
unrelated app. Resolve tools without relying on an interactive shell startup.

| Second launch observes | Result, following CLI `decide` at ef44121 |
| --- | --- |
| No responder, claim acquired | Start one window. |
| No responder, claim held elsewhere | Report already opening. |
| Verified responder | Activate that process through macOS, or report already open if focus fails. |
| Verified responder and `--machine` | Ask the user to switch in the window. Do not redirect a session. |
| Ambiguous or invalid reply | Report the error. Do not start or focus another process. |

Verify (Mac): cold and concurrent launches from shell and Dock, minimized
reopen, focus refusal, `--machine` and quit/relaunch. Compare PIDs and selected
session. Reinstall twice and check CLI and app versions agree.

M6. Replace inotify with native directory change events (prefer FSEvents for
coalesced tree changes). Arm before reading, watch the nearest existing ancestor
for missing directories and queue changes during reads. Replace watches with
each snapshot. On overflow or root replacement, rescan and rearm. Surface watch
failure without discarding readable tickets. No busy polling.

Verify (Darwin): exercise edits, atomic rename, creation, deletion, recreation,
changes during read and dropped events across tickets, config, request data and
Git-common-dir records. Verify (Mac): a local edit appears within one second.
Measure idle CPU below 1% of one core over a minute and report memory.

M7. Preserve the `open_beneath` contract for documents, evidence and cached
images. Use safe descriptor-relative opens from a pinned root, no-follow at
every component, directories for intermediates and nonblocking final reads.
Reject escapes, absolute paths, links and nonregular content. A path check
followed by reopening by name is insufficient. Keep external-open policy in the
caller. Use GPUI's default app and URL handlers only for approved targets.

Verify (Darwin): read a nested file; reject parent traversal, intermediate and
final symlinks, a FIFO and a concurrent directory/link swap without leaking
outside bytes or hanging. Verify (Mac): open an allowed file and HTTPS link in
the registered apps. A rejected target launches nothing.

M8. Keep Unix journal locking, 0600 creation, no-follow opens and inode-based
rotation cursors. A journal failure must not block reading tickets. Preserve
local note dates (`date +%F`) and system timezone semantics. Both platforms
use Jiff's `tz-system` and `tzdb-zoneinfo` features for note dates.

Verify (Darwin): race appenders, rotate while following and check every event
appears once. Refuse a symlink and exercise an unwritable directory. Compare
note dates to BSD date on either side of a timezone boundary.

### Tools and input

M9. Git remains required for checkout work. Preserve tracked-remote selection,
`origin` fallback and bounded `gh` execution, including time and output limits.
No credentials or missing `gh` means unavailable pull data, not an empty result.
For forge children only, deduplicate inherited PATH (system defaults if unset),
then append missing `/opt/homebrew/bin` and `/usr/local/bin` without starting a shell.

For `hc`, `herdr-app` and `coordinator-start` children only, search inherited
PATH, then `$HOME/.local/bin` (the default `hc` link), `/opt/homebrew/bin` and
`/usr/local/bin`. Keep the launcher's existing docket directory prefix.
Probe `hc` and the Herdr app separately: check `hc server status --json` before
client operations and `herdr-app status` before focus. A reachable `work_mac` is not proof
that local GUI focus works. With `hc`, match the correct coordinator, show live
build labels and send wakes once per eligible transition. Without the app,
retain CLI routing but report unavailable focus. Without `hc` or a responding
core, keep Local usable, fall back to `in_progress` for building, leave capacity
unknown and preserve answers even when delivery fails. Never start Herdr to
recover. Keep remote selection and delivery governed by R1–R3 and R13 in the
[remote spec](remote.md). No remote fallback to Local.

Verify (Host): fake missing, failing, slow and oversized tool replies; check
remote selection, skipped reads, saved answers and no false delivery. Verify
(Mac): compare terminal and app launch with Git and optional tools present and
absent. In an isolated session check a labeled build, routing, one wake, focus
and loss of contact. Never stop the owner's core or change its runtime.

M10. Shortcuts. Map Command-A/C/X/V in the editor, Command-C for
selected prose, Command-[ and Command-] for Back and Forward, Command-W to close
and Command-Q to quit. Replace Control editing chords and Alt-arrows only on
macOS. Keep unmodified keys, mouse navigation and focus rules. Use the system
pasteboard. Selection alone never copies; there is no primary or middle paste.
GPUI `events.rs` maps Command to `modifiers.platform`. Translate once for Local
and remote views. Never insert a shortcut as text or submit a draft with it.

Verify (Host): drive both modifier maps through editor, selection and history
tests. Verify (Mac): exchange Unicode text with another app, select without
changing the clipboard, try Option-arrows during editing, navigate both ways
and check close and quit release the endpoint.

M11. Use the system Swipe between pages gesture for two-finger Back and Forward
(docket-dnc.37.15). GPUI's macOS `events.rs` turns an ended `Swipe` into a
`Navigate` mouse down. That does not prove two-finger scrolling produces it.
Trace actual events first. If needed, use AppKit's system swipe tracking behind
the boundary. Never guess from a horizontal distance threshold. If a safe
adapter needs upstream changes, report the gap rather than claiming parity.

| Input | Single recipient |
| --- | --- |
| Enabled, completed page gesture outside a competing scroller | Existing history travel once, scoped to the active session. |
| Disabled, cancelled, momentum only or no history destination | No travel or write. |
| Scrollable content or Graph owns the gesture | Content only. No second navigation from synthetic mouse events. |

Verify (Mac): with the setting on and off, complete and cancel swipes, then
use mouse buttons and keys. Check restored selection and scroll, history ends,
forward branch after a new visit, and zero replayed owner actions.

M12. Preserve native scroll direction. GPUI supplies precise pixel or line
deltas and separate `Pinch` events. In Graph pan on precise two-axis scroll,
zoom around the pointer on pinch and retain wheel zoom for line events and
drag to pan. Respect existing zoom limits. Today Graph treats every vertical
delta as a wheel step. Do not invert OS deltas again or zoom the surrounding
list. Keep Linux input unchanged.

Verify (Host): replay pixel, line and magnification sequences with bounds and
anchor checks. Verify (Mac): compare list direction with a native scroll view
under both natural scrolling settings. Try diagonal pan, momentum, pinch in and
out and a mouse wheel. Check no history travel or unintended selection.

### Desktop and release

M13. Use GPUI's system UI font and an installed fixed-width face such as Menlo
for code. No Nerd Font dependency. Use native title bar controls and keep the
content clear of them. Follow effective system appearance at launch and on
change through GPUI's appearance callback. No Omarchy palette watch on macOS.

Verify (Mac): at 658 and 1198 logical pixels, inspect light and dark List,
Graph, code, emoji, selected text and errors. Switch live, resize, minimize,
restore and toggle full screen. Check contrast, missing glyphs, clipped rows,
traffic lights and title including a remote alias.

M14. Send normal notices to Notification Center independently of Herdr. Keep
22d's startup summary, deduplication, active-list suppression and
`notifications = false`. Preserve machine, repo, title and pull number as
applicable. Use plain text. GPUI's `system_notifications.rs` uses
`UNUserNotificationCenter` but skips unbundled processes. Bridge the current
worker to the app context without blocking the UI. Queueing isn't delivery.
Denied permission or missing bundle must not crash, repeatedly prompt or
change records. Verify delivery with the installed Docket.app, not the
unbundled M2 trial.

Verify (Host): fake the backend for suppression and duplicate checks. Verify
(Mac): allow and deny notifications, check startup and one new question and
pull, refresh twice and test disabled and unbundled runs. Inspect actual
Notification Center entries, not just dispatch logs.

M15. Mac screenshots come from the owner. When a check needs native evidence,
the build asks through the coordinator for the exact screen, steps to reach the
state, appearance, size and destination filename. For example:

> Open Local → List in the sample project. Select the first ticket, leave its
> reader open and scroll to the code block. In dark mode at 658 points wide,
> take a window-only screenshot by hand. Save the original Retina PNG without
> resizing to `builds/<ticket>/list-dark.png` in the main checkout.

Supply the actual ticket ID and an agreed destination before asking. Use
nonprivate sample content. If no image arrives, record the missing check.
Builds never run `docket ui shot` against a Mac window, launch a scratch app,
switch Spaces or use screen recording. Linux scratch rules stay unchanged.

Offscreen tests render synthetic fixtures directly in a headless GPUI context
where the renderer needs no desktop. They use no native window, live socket,
owner data or notification backend. Run these tests on display-free runners
that support them. Report unavailable renderers separately, never fall back to
a live window or present a fixture as native evidence.

Verify (Mac): the owner follows the request and supplies the original image.
Inspect the requested state, native controls, text sharpness and clipping.
Verify (Host): render a 658 by 800 fixture at 1x and 2x without a display.
Expect 658 by 800 and 1316 by 1600 pixels. Force renderer failure and verify
`shot.rs` restores selection, draft and scroll on both paths. Check exclusive
0600 PNG creation and refusal to overwrite an existing file.

M16. Keep the Linux gate. For Mac-specific changes, follow the [Mac routine](mac-routine.md).
On work_mac, verify the proposed head and run `scripts/mac/check.sh --full`
from the checkout root. Use an isolated `RUSTUP_HOME`: the script updates
stable and sets it as default. If Metal is missing, Xcode downloads the Metal
toolchain. Confirm that setup is permitted before running. Use no owner data
or credentials.

The Mac check uses optimization level 1 for Cargo's dev and test profiles to
keep `__eh_frame` below the linker's 16 MiB limit. For direct Mac builds, prefix
`cargo build` or `cargo test` with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. Line tables
and panic unwinding stay enabled, but optimized code can be harder to step
through in a debugger. This does not change the release profile.

Without `--full`, the script checks Rust, Xcode, the SDK and Metal, builds
both M1 variants, reads docket-lqi with each, compiles workspace tests and
runs platform tests. A failure skips subsequent default steps. `--full` adds
core, CLI-only and window tests even after a failure. Report any display or
permission requirements separately. A green build cannot replace interactive checks.

Verify (Darwin): record the request ID, SHA and each PASS, FAIL or SKIP.
Require all eight steps to pass and exit zero. Attach the interactive checklist
results separately before closing the epic.

M17. Coordinate `task docket:install` in dotfiles. It already honors
`DOCKET_DIR`, skips a missing checkout and invokes mise and locked Cargo with
default features. Preserve those choices and the CLI-only escape hatch. Add the
local Docket.app install and prerequisites there. The dot-6el inventory retained
Mac Homebrew setup; dot-6el.8 replaced WezTerm with Ghostty but did not verify
the Mac install. Do not depend on old terminal hooks, Linux symlinks or a
particular terminal. No dotfiles changes belong in this repo.

Verify (Mac): in an isolated install test a missing checkout, override path
with spaces, install and repeat. From a fresh shell and the Dock
open the same repo. Check no config or approvals were overwritten. Verify a
separate CLI-only install can still read tickets without a desktop.
