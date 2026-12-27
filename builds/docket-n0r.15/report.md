# docket-n0r.15: Model defaults design

**A: Model defaults page.** Put a machine-wide action in Projects, separate from each project’s Settings. The page has one choice each for builds, coordinators and chats. Per-project placement would suggest the wrong scope, so there is no second layout. The owner can request a revision instead.

Design pack: `~/dev/utils/docket/builds/docket-n0r.15/evidence/design-pack.md`. PNG folder: `~/dev/utils/docket-worktrees/docket-n0r.15-model-design/.pi/design/docket-n0r.15/`.

## Changes and picture order

Each before shows today’s Projects menu. The entry after shows where Model defaults goes in the owner-picked Option B menu from `docket-n0r.5` (two-line project summaries, icons on hover). This is a GPUI mock of that look on the pinned base, not the unmerged product code. The other afters show the destination with the real top bar and a Back button below it.

| Change | Option A shows |
| --- | --- |
| `entry-1600` | A machine-wide Model defaults action above the project filter, separate from each project’s Settings. |
| `everyday-1600` | Three choices at 1600 light. Automatic keeps separate owner and issue chat defaults. |
| `failed-1600` | Failed chat-model save keeps the edit, names the saved choice and offers retry or discard. |
| `limited-1600` | GPT-6.2 Sol hit its limit. The warning shows Claude Sonnet 5.5 in Claude Code as the fallback. |
| `missing-1600` | The saved build model is absent on this machine. The warning names the fallback without overwriting the saved choice. |
| `everyday-800` | Same everyday page at 800 dark, without switching screens or tabs. |
| `failed-800` | Retry and Discard changes remain visible in the narrow layout. |
| `limited-800` | The limited-model warning stays under Builds in the narrow layout. |

The missing state at 800 px uses the same layout as the limited state. It was originally captured but is omitted to make room for the entry comparison within the 16-picture cap.

## Findings and review

- **Visual:** Kept the real top bar, put Back below it, pictured the entry, and fixed a clipped footer at 800 px. The light theme renders the warning wash in neutral grey; explicit status and fallback text carry the meaning in both themes. The isolated before and entry frames show an issue-chat availability banner because they run without the owner’s harness config; it is not part of the design.
- **Standards:** Ready for a design round. The change is isolated behind a prototype-only environment variable and uses the window’s theme and button kit. The static frames take no events, so there is no product state machine to review. No Critical or Important findings.
- **Spec:** Ready for design review. Verified the eight comparisons in the revised picture list: entry at 1600, everyday/failed/limited at both widths, and missing at 1600. The limited GPT model falls back to Claude Code, and every page keeps the real window bar. There is no simulated agent page; the proposed enforcement lives at the save boundary. No remaining Critical or Important findings.
- **Risk:** Not applicable to fixed frames; no changes to settings, launchers, public APIs, wire formats or concurrency. The real build still needs owner enforcement, eligible-model filtering, keyboard checks, and confirmation that the notice shows the same choice as the launcher.

## Evidence

- Throwaway commits `86baa96e5e56e9729de9e1522e0bc82fde6f1392` and `52720243324cc699f02181f2555828d996fb3166` on `design/docket-n0r.15-model-defaults`, compared to `9fc4a0af8f82f4fdcea17a57fa65196d1c448f19`. Clean worktree, no push or PR.
- `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.15-model-design/target /usr/sbin/mise exec -- cargo build -p docket-cli --locked`: exit 0. `cargo fmt --all --check`, base diff `--check`, and `docket check` passed; the last printed unrelated ticket warnings.
- `python3 /var/tmp/docket-n0r.15-model-design/capture.py .pi/design/docket-n0r.15` rendered the real GPUI window with made-up data under private headless Sway; all 16 PNGs inspected. No scratch compositor or client remains. Finished Herdr command terminals: `t8b4` (first compile, saw an in-progress source edit), `t8b5`, `t8b6`, `t8b8` and `t8b9` (successful builds). No test-agent sessions.
- `statechart`: 216 states, 1,008 steps, no violations in the design model. `check-mermaid.cjs` and the native Merman SVG check both rendered all four diagrams.
- Final gate: none listed for mockups. No product behavior, live model availability, or actual setting changes tested. No Try it for this design round.

## Pictures

Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/entry-1600/before-entry-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/entry-1600/a-entry-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/everyday-1600/before-everyday-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/everyday-1600/a-everyday-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/failed-1600/before-failed-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/failed-1600/a-failed-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/limited-1600/before-limited-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/limited-1600/a-limited-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/missing-1600/before-missing-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/missing-1600/a-missing-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/everyday-800/before-everyday-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/everyday-800/a-everyday-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/failed-800/before-failed-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/failed-800/a-failed-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/limited-800/before-limited-800.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f67f2906ef16cfc5426a6acec4f284798143fd9c/docket-n0r.15/limited-800/a-limited-800.png?raw=true
