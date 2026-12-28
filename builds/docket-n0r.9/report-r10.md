# docket-n0r.9: merge #647 and recapture Settings

Captured: 6d5667c93a915a6b199690b05c6a51af145fce8b e15cf3801b07193423382ceb388163993f2f0438

Merged `origin/main` into PR #633 locally. `crates/docket-window/src/theme.rs` was the only conflict. The resolution keeps both `warning_banner` and `picker_fill` unchanged. The worktree is clean. Nothing was pushed.

## What changed in the pictures

I rebuilt `docket-cli` at both commits and recaptured all 11 [manifest images](evidence/manifest.json) in private headless Sway. The fixtures still use `music-app`, `studio`, and `laptop`, at 1600×640 in the light theme and 800×640 in the dark theme. The PNG names and manifest are unchanged.

All 11 images show the same #647 changes in the top rail and footer:

- **Local** and **All projects** (shortened to **All** at 800 px) lose their filled backgrounds. **Pairing** gets the thicker bottom edge of an action button.
- The selected **music-app** tab trades its tinted fill and full-width underline for a thin outline, neutral fill and foreground text, and an inset accent underline.
- **Projects** and **Set limit for all projects** lose their boxes. **Check-ins: 0 enrolled** loses its filled background. The labels, icons, and dropdown arrows stay visible.

The remaining pixel differences are listed below. Every listed button gets #647's thicker bottom edge. **Back**, **History**, and **All steps** stay pixel-identical because they now use the flat boxed navigation style.

| Capture | Base vs. previous base | Head vs. previous head |
| --- | --- | --- |
| `synced-1600` | Rail, footer, **Use this** (24,488 px) | Rail, footer, **Use this** (24,488 px) |
| `here-only-1600` | Rail, footer, **Use this** (24,488 px) | Rail, footer, **Use this**, **Set up the repository** (24,790 px) |
| `disagree-1600` | Rail, footer, **Use this** (24,488 px) | Rail, footer, both **Keep** buttons on each of two questions (25,216 px) |
| `here-only-800` | Rail, footer, **Use this** (21,336 px) | Rail, footer, **Use this**, **Try again** (21,502 px) |
| `disagree-800` | Rail, footer, **Use this** (21,336 px) | Rail, footer, both **Keep** buttons on each of two questions (22,064 px) |
| `sync-failed-1600` | No base image | Rail, footer, **Use this**, **Try again** (24,654 px) |

The sync badges, banners, copy, and extra actions are still this branch's additions relative to main. None changed since the previous capture except for #647's button edges. No screen content moved or changed visibility. During capture, **Set up the repository** opened the private-repository instructions, **History** opened with disagreements still pending, **Keep** resolved just the chosen question, and **Try again** sent the offline save to `laptop`. No scratch windows remain.

## Checks

All Cargo checks ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --lib --locked settings` | 91 passed |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test contract --test guard` | 22 passed |
| `cargo test -p docket-window --lib --locked` | 1,264 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo fmt --all --check` and `git diff --check` | Passed |
| `docket check` | Valid, no errors. Existing ticket-state warnings. |

The full repository gate was not run. The picture comparison and check logs are in `/var/tmp/docket-n0r9-r10.6TdTXP/`.
