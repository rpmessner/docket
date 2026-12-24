# Graph Backlog mockup

Recommend **Muted Backlog (mockup)**, slug `muted-backlog`. A deferred ticket with no live blocker uses the existing Muted colour and Layers mark and says **Backlog**. The Layers mark and label distinguish it from Done (dot) and Ready (ring). No second style is needed at either pictured width.

An open blocker wins. In the Team invitations set, `harbor-2.3` is deferred but remains red and says **Blocked**. The red arrow connects the ready prerequisite to the Blocked card. The other deferred ticket says **Backlog**. Holds and closed parents keep their existing precedence; they are not pictured.

## Pictures

Folder: `~/dev/utils/docket-worktrees/docket-xg4.48-backlog-design/.pi/design/docket-xg4.48/`.

| Change | What to compare | Files in evidence order |
|---|---|---|
| `backlog-and-blocked-1198-dark` | Workspace launch. Three Backlog cards turn muted; Publish the workspace stays red. Compare against the Ready and Done cards. | `before.png`, `muted-backlog.png` |
| `backlog-and-blocked-658-light` | Same Workspace launch cards, in the narrow light window. | `before.png`, `muted-backlog.png` |
| `blocker-wins-1198-dark` | Team invitations. Schedule invitation emails is also in Backlog but stays Blocked because its prerequisite is open. | `before.png`, `muted-backlog.png` |
| `blocker-wins-658-light` | Same Team invitations cards, in the narrow light window. | `before.png`, `muted-backlog.png` |

Design pack: `builds/docket-xg4.48/evidence/design-pack.md`.

## For the implementation round

- Make the Graph distinguish Backlog-only tickets from Blocked tickets in its state projection. Use the repository's blocker resolution, including foreign blockers. Keep closed tickets, closed parents, holds and open blockers on their existing paths. Add a regression test for the two pictured cases.
- The Graph breadcrumb and epic picker share counts in `graph/breadcrumb.rs`; count Backlog separately from Blocked. Add Backlog to the Graph legend in `graph.rs` with the same mark. `theme.rs` already assigns Muted to Backlog. Keep Backlog out of the automatic camera's blocked-attention tier in `graph/diagram.rs`.
- Audit shared-state readers in the same change if adding `graph::State::Backlog`: List status filters and presets (`list.rs`, `list/view.rs`), the epic progress Blocked badge (`epic_progress.rs`), the epic-map grouping and Board lane counts (`graph/summary.rs`, `graph/dashboard.rs`), approval/display and ready filters, and CLI Graph state output. A Graph-only projection can leave their contracts intact. In either case Board still excludes parked tickets from its lanes and the Backlog tab still shows them.

## Evidence

- Built the throwaway code with `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --offline --locked -p docket-cli`. Exit 0. The prototype commit is `bd8552c8e33d6d9a68f1332e14dae1944940528a`. Compile terminal `t7ht` exited; no child agents ran.
- Captured eight PNGs from the native Graph in private headless Sway with the same fixture, zoom and crop within each pair. The baseline uses the same executable with the mockup switch off. Verified that the Ready card, the Blocked card and their connecting edge are pixel-identical within all four pairs. The sampled Muted ink against the card fill measures 6.91:1 dark and 5.90:1 light. The private compositor and all four window PIDs exited.
- `cargo fmt --all --check` and `git diff --check 80a001c7fc96bca99fc5d637671fe9bf0a8140eb...HEAD` passed. `docket check` in the main checkout reported `valid: true`, no errors and unrelated claim warnings. No closeout or product gate was listed for this mockup-only round.

## Review notes

- Standards: No Critical or Important findings. `Card::new` repeats the eligibility checks for the temporary visual switch. Keep that duplication out of the real implementation.
- Spec: No Critical or Important findings. Both cases are pictured at both widths. The existing small-zoom label cutoff stays the same. The prototype counts the cards separately; the final Graph legend still needs the matching entry.
- Risk: Not triggered. The commit does not change persistence, shared config, wire state or public APIs. No product tests, live holds, closed-parent captures or production rollout were part of this round.

## Pinned pictures

Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/backlog-and-blocked-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/backlog-and-blocked-1198-dark/muted-backlog.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/backlog-and-blocked-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/backlog-and-blocked-658-light/muted-backlog.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/blocker-wins-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/blocker-wins-1198-dark/muted-backlog.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/blocker-wins-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8dad45bdf465b4ab82d18bfe7d0f4517b98af075/docket-xg4.48/blocker-wins-658-light/muted-backlog.png?raw=true
