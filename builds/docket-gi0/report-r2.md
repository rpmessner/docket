# docket-gi0: Factory view mockups

**Recommend Flow map** if the key question is how work moves through the factory. Choose Stage board if scanning ticket titles matters more than following the arrows. No product change to publish or merge.

- **Flow map mockup:** arrow-linked stages contain ticket IDs and counts; other allowed routes sit below the map so the main arrows stay readable.
- **Stage board mockup:** Intake, Make & check, and Ship contain stage stacks with full ticket titles and each stage’s allowed next moves.
- **Before:** today’s All projects Graph shows epics by project, not live builds by factory stage.

Both options show the same 15 synthetic builds across Harbor, Relay, and Orchard. Build holds five. Go, Design pick and Approve PR are labeled owner gates. `har-105` sits in Correct with its off-graph origin, Design. The two Orchard builds sit in Unstaged. The fixture uses the real `factory.yaml` for routes and gates and generated tickets, live-terminal rows and loop logs for occupancy. The prototype does not read real projects. In a product build, use the last stage move in each running build’s loop record, not the ticket’s `stage` field.

## Evidence

Folder: `~/dev/utils/docket-gi0-factory-view/.pi/design/docket-gi0`  
Design pack and full critique: `~/dev/utils/docket/builds/docket-gi0/evidence/design-pack.md`

Evidence order and option/change mapping:

Baseline for **Wide dark** (shared)
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-1198-dark/before.png?raw=true

Baseline for **Narrow light** (shared)
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-658-light/before.png?raw=true

**Flow map mockup** / **Wide dark**
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-1198-dark/stage-map.png?raw=true

**Flow map mockup** / **Narrow light**
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-658-light/stage-map.png?raw=true

**Stage board mockup** / **Wide dark**
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-1198-dark/stage-board.png?raw=true

**Stage board mockup** / **Narrow light**
Image: https://github.com/rpmessner/docket/blob/d65f399c461a2855a3499f06ce15c863891e3336/docket-gi0/graph-658-light/stage-board.png?raw=true

## Review notes

- **Standards:** Fixed an Important finding: removing old selection state had left a debug-only attribute on the existing breadcrumb `jump` field. The final `graph.rs` diff contains only the debug-only prototype module and opt-in render hook. No new machine, dependencies or lint exceptions. Hard-coded map geometry is for these pictures only.
- **Spec:** Fixed two Important findings from the previous round: the Flow map now shows every build without selecting a stage, and its five Build chips stay inside the stage card at 658 px. Both options show every fixture ticket exactly once, the three gates and the off-graph origin. The unmodified All projects Graph path is the baseline; no product navigation or approval action was added.
- **Risk:** No change to production persistence, public APIs, shared config, or concurrency. The private fixture files and Herdr response stub stay in per-capture temporary directories. The renderer is debug-only and needs explicit fixture and variant environment settings; the baseline ran without them.
- **Visual:** The map makes the direction and Review/Correct loop clearer, at the cost of reading ticket IDs and a denser Other routes line. The board makes ticket titles clearer, at the cost of a taller narrow view and weaker directional cues. The design pack lists the fixes and remaining trade-offs per lens.

## Verification and handoff

- `nice -n 19 env CARGO_BUILD_JOBS=3 cargo build -p docket-cli --locked --offline` exited 0 for the pictured code. The final source-only fix restores an unconditional field that was already active in the debug binary.
- `python3 scripts/factory-view-mockup.py --binary target/debug/docket --factory ~/dev/utils/skills/factory/factory.yaml --evidence .pi/design/docket-gi0 before stage-map stage-board` exited 0 in `t6bs`. Read the cropped PNGs and checked the 15 IDs; OCR misread two board IDs, which are legible in the PNGs. Private Sway app PIDs exited; no `gi0-sway-*` runtime remains and Hyprland showed only the existing Docket process.
- `git diff 29730edbf4c0191cd17c404208c147a63857b16d...HEAD --check` and `cargo fmt --all --check` exited 0 at final HEAD `ecf0fd4a2d694e3d7f7aa90d451075de0efe9f14`. `docket check` reported `valid: true`, no errors, and unrelated ticket warnings. Closeout gate commands: none listed for this throwaway design round. No product tests, live stage refresh, or Try it in scope.
- Throwaway commits: `b1544fc1` (port prior mockup), `ecf0fd4a` (all occupants and cropped evidence). Capture/build terminals, all exited: `t6bb`, `t6bf`, `t6bk`, `t6bn`, `t6bp`, `t6bs`. No child agents started.
- Remaining: owner picks a pictured layout or requests another round. Retire this branch; implement only after the pick.
