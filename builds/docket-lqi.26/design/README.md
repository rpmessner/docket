# Design pack: Docket app icon · docket-lqi.26

## Data
Skipped: no table or column changes.

## State
Skipped: no state table or event changes.

## Flows
Skipped: Data and State are both skipped.

## UI
At 1f3b796e, scripts/mac/install.py sets no bundle icon. These are proposed replacements for the generic icon, not screenshots of an install. No Linux desktop entry found in the repo. View at 100% for pixel sizes. Docket is centered in every row.

- **Ticket D (recommended)** — A ticket punch turns the initial into a stub; the D stays legible at 16 px. [Dock/Finder](stub/mac.png) · [Launcher](stub/linux.png)
- **Card file** — A cyan drawer holds layered work cards; it can read as a file manager. [Dock/Finder](index/mac.png) · [Launcher](index/linux.png)
- **Branch** — A dark fork echoes the branch symbol in pull requests but suggests Git more than ticket tracking. [Dock/Finder](fork/mac.png) · [Launcher](fork/linux.png)

Visual review: fixed a minor composition issue by adding neighbors to the 512 px rows. Below 48 px the D omits the tear line to avoid speckling. No open hierarchy, typography, color, density or affordance issues. Caption contrast is 15.1:1 light and 14.4:1 dark. Brand lens skipped (no mood, voice or tokens document); colors follow crates/docket-window/src/theme.rs. No interactive flow.
