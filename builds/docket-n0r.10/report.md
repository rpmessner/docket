# docket-n0r.10 · Move projects to settings (design only)

## Option A: Compare in Project Settings

Open a project's Settings and compare how it works now with how it would work after moving. Only a matching comparison offers **Confirm move**. Confirmation stays on the same project. **Return to type** takes the old button's spot until the last move. One option: the same layout serves the matching, blocked, and Production fallback cases.

Design pack: `~/dev/utils/docket/builds/docket-n0r.10/evidence/design-pack.md`.
Pictures: `~/dev/utils/docket-worktrees/docket-n0r.10-move-design/.pi/design/docket-n0r.10/`.
Throwaway commits on `design/docket-n0r.10-move`: `0f78849f0f5b067f3107474171befb39badccebb` and `8d75491f89f52bb56f722f9238c293cdb3347227` (capture HEAD).

## Changes in picture order

Each row maps option A to a before and after. The before is today's Settings for the same fixture, the nearest state because today's window has no move screen.

| Change | Today's frame | A: proposed frame |
| --- | --- | --- |
| `not-moved-1600` | `before-not-moved-1600.png` | `a-not-moved-1600.png`: Not moved, Change type stays in the header, and Compare before and after opens the preview. |
| `before-after-1600` | `before-before-after-1600.png` | `a-before-after-1600.png`: matching stage and approval answers, extra protected folders, runner, and Confirm move. |
| `difference-1600` | `before-difference-1600.png` | `a-difference-1600.png`: a visual change would skip Try it and change who runs builds. No confirmation. |
| `unreadable-type-1600` | `before-unreadable-type-1600.png` | `a-unreadable-type-1600.png`: Production fallback is explicit, the coordinator stays in charge, and the checks match. |
| `moved-return-1600` | `before-moved-return-1600.png` | `a-moved-return-1600.png`: Uses settings and shows Return to type while one other project still uses its type. |
| `moved-last-1600` | `before-moved-last-1600.png` | `a-moved-last-1600.png`: regular Settings, with neither a type button nor a move banner. New projects still start from Production; no permanent migration message. |

## Pinned pictures

Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/not-moved-1600/before-not-moved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/not-moved-1600/a-not-moved-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/before-after-1600/before-before-after-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/before-after-1600/a-before-after-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/difference-1600/before-difference-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/difference-1600/a-difference-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/unreadable-type-1600/before-unreadable-type-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/unreadable-type-1600/a-unreadable-type-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/moved-return-1600/before-moved-return-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/moved-return-1600/a-moved-return-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/moved-last-1600/before-moved-last-1600.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a5c617279b82f7bcf56d5b23dadd476343240cf5/docket-n0r.10/moved-last-1600/a-moved-last-1600.png?raw=true

## Review notes

- **Standards:** Reviewed the three-file diff against `0d061683ebaf2460c65cac62e08e16584f37658c`. The fixture uses the Settings theme and controls and keeps its transitions in one declared `docket_fsm` table. No open findings for the throwaway branch.
- **Spec:** All six requested states are pictured. Confirm appears only on matching examples. The action changes only the in-memory fixture. The current Change type control and proposed Return to type are shown as placements, not enabled for mock writes. No real rule comparisons or writes are claimed.
- **Risk:** No core, on-disk format, CLI contract, or shared configuration changes. Capture replay used disposable Git projects, private HOME and XDG folders, and private headless Sway. It confirmed both moved views, checked that the difference had no primary action, and found no follows marker or change to the fixture registry after each capture.
- **UX:** Used a narrower native viewport to keep the header's build-handler label by the comparison. The blocked banner now names both the Try it change and its effect on who runs builds. The last state returns to ordinary Settings with no migration banner. The pack records the visual review and the unpictured cases. For future captures like this, compare the last content column with the right edge of the header before sending; a fixed viewport can leave unnecessary space when the body has a maximum width.

## Verification

- Rebuilt before from the brief's base and after from the prototype with `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=/var/tmp/docket-n0r.10-move-design/target /usr/sbin/mise exec -- cargo build -p docket-cli --locked`. Both exited 0. Baseline source was under `/var/tmp`, not `.pi`.
- `python3 /var/tmp/docket-n0r.10-move-design/capture.py .pi/design/docket-n0r.10` exited 0. All twelve light pictures use a 1200 px viewport. Comparison pairs are 1200×536; Settings pairs are 1200×789. Filenames keep the `-1600` suffix for the evidence mapping. Crops omit outer app chrome but keep the build-handler label. Logs: `/var/tmp/docket-n0r.10-move-design/{before-build,r2-build,r2-capture}.log`.
- All three diagrams rendered in Docket's native renderer and passed `check-mermaid` in Chromium (0 bad). TLC checked 49 states with no broken rule. This is an abstract model, not proof of live activation.
- `cargo fmt --all --check`, `git diff --check` against the base, and `docket check` passed. Docket reported existing tracker warnings only. The brief excludes a product gate and lists no `--gate` commands. No product tests or browser preview.
- No child Pi sessions. Command terminals: `t9f4`, `t9f8`, `t9f9`, `t9fb`, `t9fd`, `t9fg`, `t9fh`, `t9fj`, `t9fk`, `t9fn`, `t9fp`, `t9fs`, `t9fx`, `t9fz`, `t9g3`, `t9g4`, `t9g5`, `t9gc`, `t9gd`. They have exited. No scratch window remains.

## For the implementation round

Run spec checks 1 and 11 against actual projects only after the design pick. Verify recorded pull and stage parity, protected folders, the running-build rule copy, `repo rules` and `pull show` switching together, and the return cutoff. Keyboard focus order and handling a changed comparison at confirmation are not tested by these pictures. No production build, publish, or Try it.
