# docket-boo.4 — current-main recapture

Captured: 0f2ebb393cf44131e00dd5699196ead12af3e1aa a26be0b617ce21aad1e740d617e864c7ed154abd

Merged current main into `feat/docket-boo.4-status-column` without conflicts. The full gate passed on the merge commit, including all 1,270 window tests. The branch is clean and was not pushed.

Recaptured all five [manifest pairs](evidence/manifest.json) using normal `cargo build --locked -p docket-cli` binaries, separate Cargo target directories, and private Sway endpoints. All four endpoints used the same synthetic checkout at 1600 × 1000. The [wide List](evidence/r3-after-light-list.png) shows the aligned column and `1 stuck`; the [narrow List](evidence/r3-after-dark-list-narrow.png) puts the status and reason beneath the title. The [Graph reason](evidence/r3-after-light-graph-reason.png) and [unreadable question](evidence/r3-after-dark-ticket-question.png) were recaptured too. No scratch window remains.

To try it on this head, narrow the List pane, then click the Stuck count. Only the failed Field Guide build should remain in List; the ticket finishing up should not. CLI parity was checked on the synthetic fixture, not across the owner’s live projects. `docket-aig` is ready to close with this build.
