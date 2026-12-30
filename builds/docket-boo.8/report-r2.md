Built option B on `feat/docket-boo.8-remote-home`. Home sits beside Board and reads the selected project’s page from the peer, in the peer’s own slot order. It has no build or edit controls. Decisions keeps its controls when open beside Home. When contact drops, Home keeps the last page and shows its age; an older peer gets the update message without losing its other tabs.

Captured: a0befca764428c2082591e0491d6fe0584148962 5bce2d4ec2a0bb0afaa89e3171a5c061cd319c16

[Evidence manifest](evidence/manifest.json): four matched 1600 × 1000 light-theme pairs from private Sway, using normal dev builds, isolated Herdr and the same stub forge. The Home body differed by zero pixels between [online](evidence/boo8-after-remote-home.png) and [offline](evidence/boo8-after-offline.png). The [narrow notice](evidence/narrow.png) wraps below the warning.

- The scratch peer’s [own Home](evidence/local-home.png) and remote Home both showed the radio build, the ramp signs in review, and Harbor’s lettering and sailing map at #1 and #2. The integration test also checks that filtering to one project does not renumber the machine-wide queue.
- An actual older viewer opened Board and List against the new peer. The new viewer opened the old peer’s Board, List, Graph, Timeline and Backlog, and [approved scratch work](evidence/approved.png) from Decisions beside Home. The Go mark was verified on the old peer. A signed GitHub pull approval was not attempted; the forge was a stub.
- Checked an initial Home read failure, repeated Home-only failures while the general connection stayed online, reconnect, and `/` and Enter on read-only Home. The age kept counting from the last successful Home read.
- The full gate passed (`nice -n 19`, three Cargo jobs and three test threads), including Clippy, workspace tests and guards. `docket check` was valid with existing queue warnings. Scratch processes are stopped. Nothing was pushed or changed on the work Mac.

To try it: open a paired machine, select a project and click **Home** beside **Board**. Compare its queue with Home on that machine. For the Triage merge, use one `reader_status` helper: Home passes `trailing_detail = false`; Triage should pass `true` to preserve its approved placement.
