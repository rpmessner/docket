Merged #676. Home and Triage now share one `reader_status`: Home puts recovery instructions beside the warning and wraps them below at narrow widths. Triage keeps its detail right-aligned. Both put the snapshot age beside the warning.

Captured: 07b68c1bba5553df33788516dbf77e7d015d267b 724933c39489636a009784e0699d225a93152e5c

[All four pairs and extras](evidence/manifest.json) were recaptured in private Sway. Both main and the branch ran normal dev builds at 1600 × 1000 with the same light theme, scratch Herdr peer and stub forge. The Home body still differs by zero pixels between online and offline. See [Triage’s preserved placement](evidence/boo8-r3-after-triage.png) and [Home’s narrow wrap](evidence/boo8-r3-after-narrow.png).

Compared the scoped Home against the scratch peer’s own Home: same build, review and #1/#2 queue. Checked first failure, repeated Home-only failures, keyboard input and reconnect. Main read the new peer, and the branch opened the older peer’s Board, List, Graph, Triage, Timeline and Backlog. Work approvals beside Home saved a Go mark on the older peer. No real forge approval was attempted.

Focused checks passed: 68 machine-window tests, both versioned snapshot reads, and the scoped slot-order test. The full gate passed with three Cargo jobs and three test threads. `docket check` was valid with existing queue warnings. The branch is clean; scratch processes are stopped. Nothing was pushed or changed on the work Mac.

To try it, open a paired machine, select a project and click **Home** beside **Board**. Switch to **Triage** to see its machine-wide order and right-aligned notice.
