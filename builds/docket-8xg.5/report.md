# Remote Triage design round

[Compare A and B](design.md). I recommend **A**: it drops the editing strip and puts the compatibility notice and snapshot age beside the content they explain. Start with the read-only and out-of-contact rows.

The 12 pictures are native 1600 × 1000 light-theme captures against main `57b6eaf5`. Both variants showed the three columns without edit controls, kept the last page after disconnecting, and let me open List on the old-peer fixture. Board, Graph and Backlog were reachable. In B, selecting a card changed only the detail footer. The build, format check, staged diff check and `docket check` passed; docket reported existing warnings. The private session is closed.

The local reference commit is `4b23b316` on `proto/docket-8xg.5-design`. For review, open the linked pictures side by side. The private capture fixture remains at `/tmp/docket-8xg5-design/` if a recapture is needed. Real peer compatibility and Triage-specific publishing, caching and age are build work; nothing was pushed or built for merge.
