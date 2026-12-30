Design only: [design.md](design.md) has 12 before/A/B pictures and the ticket checks. Open its offline row to compare the notice placements. I recommend B: it matches remote Triage and leaves the work still when contact drops.

Reference commit: `e6ac6554` on `proto/docket-boo.8-design`; not pushed or for merge. Both binaries built with `cargo build -p docket-cli --locked -j 4` in the normal dev profile. Private Sway runs checked four views per version and opened Board, List, Graph, Timeline and Backlog on the old fixture. A pixel diff of B’s online and offline Home body found zero differences. `cargo fmt --all --check`, `git diff --check`, and `docket check` passed. The scratch window and processes are stopped.

The snapshot and its clock are fixture data. The build still needs real old/new peer compatibility, live publication and refresh checks, and the existing approvals check. No real machine or tickets were captured or changed.
