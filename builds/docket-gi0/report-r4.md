# docket-gi0: Factory flow recapture

Captured: 679b574191c8939b34a607dca786712578865c73 a8ba2471bcb5c33e7419cba22ae31e8c5ee75296

Visual change: docket-gi0/graph-1198-dark: In All projects Graph, Factory flow shows live builds in their stages, with arrows and owner gates.

Visual change: docket-gi0/graph-658-light: At 658 px, ticket IDs wrap within their stage boxes and both Orchard builds remain visible under Unstaged.

## What changed

Merged cached `origin/main` without conflicts as `chore(docket-gi0): merge main into fix/docket-gi0-factory-view`. No product edits. Replaced the four PNGs and overwrote `builds/docket-gi0/evidence/manifest.json` with the same keys and filenames. Verified all four published-input files match the new captures byte for byte.

## Pixel comparison

`magick compare -metric AE` on the cropped panes:

| Change key | Crop (Before / After) | Before vs round 3 | After vs accepted After | After vs owner pick |
|---|---|---:|---:|---:|
| `graph-1198-dark` | 1198×490 / 1198×579 | 16.4314 (2.79912e-05) | **0 (0)** | 3502.12 (0.00504889) |
| `graph-658-light` | 658×490 / 658×701 | 14.0497 (4.35757e-05) | **0 (0)** | 6270.52 (0.0135944) |

### After differences from the accepted images

None at either width. Main changed gate-slot tooling and its records, not the window or the Rust build inputs. No After pixel changed. The differences from the picked mockup are identical to round 3: the Epic map button, measured arrow tips, the real `Review → Close-out` route and its effect on wrapping, and the Unstaged wording. The narrow Merge approval row is still four pixels taller than in the mockup to fit its wrapped label and three IDs.

### Before differences from round 3

All changed Before pixels are in the existing 11 px animated build markers on the Harbor and Orchard epic cards. The captures caught different rotation phases. No text, layout, or card contents changed. The changed bounds are x=36–46, y=180–190 and y=354–364 in dark; x=36–46, y=180–190 and y=377–387 in light. This is capture timing, not a change from main.

## Review notes

- **Standards:** The merge leaves the accepted product diff unchanged. The Graph mode still uses `docket_fsm::machine!`, and `git diff --check` passed against the brief base. No new findings; the gate-slot implementation already on main was outside this review.
- **Spec:** The new After captures are pixel-identical to the accepted pair. Both show the 15 fixture builds, three owner-gate diamonds, the off-graph origin, and the two Unstaged builds. The capture also appended Build → Review and saw `har-102` move in both windows without a PID change. No new findings; no browser review for this native view.
- **Risk:** The product reads the existing feeds and writes no ticket, loop, or approval. The native replay confirmed the normal Epic map entry and the live refresh; status and write contracts were not re-tested. No new product risk found from the main merge.
- **UX:** The Build queue stands out without moving any IDs outside their boxes (common region). The two Review/Correct arrow directions remain distinct (continuity). Labels and wrapped routes remain legible at 658 px. No new hierarchy, density, composition, type, color, or affordance issues. Brand was not in scope.

## Try it

In the candidate window, choose **All projects → Graph → Factory flow**. Expect tickets inside stage boxes, with tickets lacking a matching stage under **Unstaged**. Select **Epic map** to return. Nothing was installed over the owner's window.

Native replay, from the build worktree:

```sh
python3 .pi/gi0/capture.py --before .pi/gi0/r4/docket-before --after .pi/gi0/r4/docket-after --factory ~/dev/utils/skills/factory/factory.yaml --evidence .pi/gi0/r4/captures --debug .pi/gi0/r4/debug before after
```

The unchanged script seeds 15 made-up builds, takes two pairs of crops, and exits private headless Sway. Replay `t79j` exited 0; all four window PIDs exited and no `gi0-sway-*` runtime remained. No preview service, database, browser walkthrough, or video applies. No child agents started. Work terminals `t78y`, `t791`, `t798`, `t79b`, and `t79j` have exited. The first capture stopped at the missing mode button because shared Cargo output supplied the Before binary twice. The successful replay used a clean, separate After build and checked that the two binaries differed.

## Final gate

Not run, per the recapture brief. Publish runs the gate at `a8ba2471bcb5c33e7419cba22ae31e8c5ee75296`. `docket check` returned valid with no errors and unrelated ticket warnings. The worktree is clean; nothing was pushed.
