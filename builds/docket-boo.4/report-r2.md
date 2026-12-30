# docket-boo.4 — aligned status column

Commit: `541c6d58d119f53d23cd39c52acba47d5af468d3` on `feat/docket-boo.4-status-column`.
Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 541c6d58d119f53d23cd39c52acba47d5af468d3

List, Graph, ticket readers, the temporary Board lanes, and the footer use the shared ticket-state decision. List lines up state and reason, then puts both below the title when the pane narrows. Graph keeps neutral borders and shows reasons by hover or keyboard focus. The reader separates the reason from the status and metadata. Timeline is unchanged.

**Try:** In List, narrow the ticket pane and check that the status stays with its ticket. Open Graph and Tab to a state with a reason. Click the footer’s Stuck count; List should show failed or overdue work, not work finishing up.

**Checked:** `docket check`, formatting, and warnings-denied workspace Clippy. The initial full gate exposed window tests that still expected the old statuses and layouts; the focused reruns exercised the updated assertions. In private Sway, the Field Guide fixture matched the CLI states, the footer went from 2 stalled to 1 stuck, its click opened only the stuck ticket, and the Finishing up toggle hid and restored the handoff ticket. Both unreadable reasons and Graph’s keyboard reason were checked. No scratch window remains.

**Pictures:** [manifest](evidence/manifest.json), [narrow List (dark)](evidence/after-dark-list-narrow.png), [Graph keyboard reason](evidence/after-light-graph-keyboard.png), [unreadable question (dark)](evidence/after-dark-ticket-question.png). The matched pairs use 1600 × 1000 light and dark windows; the narrow List uses a 38% ticket pane. All tickets in the pictures are synthetic.

**Still open:** The final full gate for this commit is queued for a gate slot; see `~/.cache/docket-boo4-build/final-gate.log`. I compared with the CLI on the fixture, not across every live project. The Home spec supersedes `docs/specs/status-vocabulary.md`; `docket-aig` can close with this build once it clears verification.
