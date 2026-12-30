# Remote controls: build report

Commit `a63bf021` on `feat/docket-euh.6-remote-controls`. Option A puts the shared action button and ⋯ on the right of remote cards. Backlog gets Copy number and Bring back epic; the reader uses directional links. Cached Bring back and Done are disabled without moving, and step drafts still work offline. No remote permissions changed.

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 a63bf02112a8d62a0bb0e0a3f8987697b8cb74f1

[Six before/after pairs](evidence/manifest.json): normal dev binaries, 1600 × 1000 light theme, the same fictional Harbor project and Boathouse machine in private Sway, and the same Herdr and forge stubs. [Extra states and greyscale samples](evidence/extra/) include the [pull refusal menu](evidence/extra/pull-refusal.png) and an [offline step draft](evidence/extra/offline-step-typed.png).

**Checked.** The full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed, including all 1,280 window tests, contrast in all three test themes, hover/press/focus layout, and planted violations of the shared-control rule. `docket check` reported no errors and the existing warnings. In Sway, Return copied the offline ticket number without opening it; Escape, Down, and Return reached a local step draft. The reader opened the document and went back. One click approved a fictional ticket from [Backlog](evidence/extra/one-click-backlog.png) and another from [Work approvals](evidence/extra/one-click-work.png). The scratch window and stubs are closed.

**Still open.** The [standalone local Questions view](evidence/extra/grey-standalone-questions-docket-euh.8.png) still has multiple worded keys; the coordinator filed `docket-euh.8`. The greyscale samples need a reader who hasn't read the spec. The automated and scratch checks cover representative routes, not every conditional mouse and keyboard route in the inventory. Paired approval was exercised in simulation, not against a live peer; live chat recovery was not tried.

**Try it after install.** Open another machine's tab and use Backlog and the review queues as usual. Tab from the main action to ⋯, open it with Down, then close it with Escape. After a normal day, note any action you had to look for and which screen it was on.
