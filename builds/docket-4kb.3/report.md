# docket-4kb.3 — Graph controls, mockups only

I recommend **toolbar**. It keeps the arrows beside Epic map, shows more of the title at 658 and needs no new menu. **Breadcrumb** puts the name first and offers a direct jump via the counter, at the cost of one fewer visible word at 658. The jump menu is a proposal, shown closed, not implemented.

Folder: `~/dev/utils/docket-graphround/.pi/design/docket-4kb.3/`. Both options cover both changes. All four local blobs match `pr-assets` e0a34686a189d1032d139088a26929026df76e20. Exclude `today-658.png` and `today-1198.png`.

## toolbar

Change: graph-658 — Epic map, arrows around the counter, name, icon counts, zoom.

Image: https://github.com/rpmessner/docket/blob/e0a34686a189d1032d139088a26929026df76e20/docket-4kb.3/graph-658/toolbar-658.png?raw=true

Change: graph-1198 — full title and labelled counts with legend dots.

Image: https://github.com/rpmessner/docket/blob/e0a34686a189d1032d139088a26929026df76e20/docket-4kb.3/graph-1198/toolbar-1198.png?raw=true

## breadcrumb

Change: graph-658 — Epic map link › name, badges, arrows around the jump menu, zoom.

Image: https://github.com/rpmessner/docket/blob/e0a34686a189d1032d139088a26929026df76e20/docket-4kb.3/graph-658/breadcrumb-658.png?raw=true

Change: graph-1198 — full breadcrumb and labelled badges.

Image: https://github.com/rpmessner/docket/blob/e0a34686a189d1032d139088a26929026df76e20/docket-4kb.3/graph-1198/breadcrumb-1198.png?raw=true

## UI and checks

Both add zoom buttons over existing zoom behaviour. Added bundled Lucide `zoom-out`, `scan` and `zoom-in` from lucide-static 0.468.0. Scan and the percentage form one “Reset view” button, between “Zoom out” and “Zoom in”. The arrows are “Previous epic” and “Next epic”. Keep the full name and state labels available on hover. Counts follow the legend: Building, Ready, Blocked.

The offscreen GPUI fixture loads six synthetic epics with 30 children, including docket-dnc.37.17 and a 160-character title. It opens Graph and advances from docket-q4a to docket-dnc.37, checking the existing Epic 2/6 before rendering. The count uses the same category iterator as the arrows, not the repository total. One ticket building, one ready, two blocked, one done. No desktop windows or scratch terminals.

Inspected all six whole-window PNGs at native size. In both options GPUI prepaint assertions checked adjacent bounds never intersect and rounded vertical centres match. At 658×760 the row runs x=16–642 (exclusive end), centre y=152; at 1198×760 x=16–1182, centre y=109. No cut glyphs, overlap or spill. At 658 the title ends “Keep decision history…” or “Keep decision…”; both show all 90 characters at 1198. All four top 175-pixel strips matched the final rerender exactly (ImageMagick AE 0). Graph animation remains live between captures.

UX critique: fixed narrow counts relying on colour alone (major, colour/affordance) with distinct glyphs and tooltips. Fixed mid-word truncation (minor, typography/density) with word breaks and Rail 12.5 px text. Composition and hierarchy: no remaining issues in these frames. Proximity: 2 px inside Rail groups, 8 px between groups. Brand lens skipped: no mood, voice or tokens document.

Map keeps its filters, not zoom controls. Keep first/last unavailable arrows disabled, omit navigation for a single epic, and preserve the existing selected-ticket heading, copy-number affordance, empty and error messages in the real build. No loading or partial state added. No schema, state machine or flow changes in this round.

## Review against 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c

Standards: fixed the overlong mock renderer and switched to the create-only capture writer. No open findings. Spec: both requested widths and options verified; no open mockup findings. Risk: test-only controls and fixture, no persistence, wire, public API, config or concurrency changes. No production interaction or responsive behaviour beyond the pictured cases assessed. The word limits are fixture-specific; measure available space in the real build.

Throwaway commits: ab2df59edcda1da93ce37e9028fa674309493d00, 2447c8770914beed0bfbcf1adabfd63f94e957f3. Do not merge. Graph tests: 8 passed. Final graph_round: 1 passed, 0 failed. `docket check`: valid, unrelated docket-4bo.13 warning. Gate started before coordinator waived it; stopped at Clippy (too_many_lines, exit 101). After splitting the renderer, `cargo fmt --all --check` and warnings-denied workspace Clippy passed. Full gate not rerun per coordinator. Next: owner picks a layout before a separate build.
