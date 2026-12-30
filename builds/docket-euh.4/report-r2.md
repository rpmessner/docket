# Review desk actions

Captured: 2cfa9a1fcd1b6abc839317394526fd7cca075738 7a4214de3d373be00ae2a35f0cf67eb5dc0a0549

Option B puts chat and ⋯ on the left and one filled decision on the right. Choice and design answers, PR checks and evidence, and the existing response forms and receipts keep their behavior. The merge with #667 keeps its above-right ticket menu and the Review desk’s above-left menu in the shared control.

In Review desk, open a confirmation and type, then clear the answer. **Accept** becomes **Send answer** and returns when you clear it. The recommendation, evidence request, and Not now are in ⋯. In a blocked PR, **Send back** is filled and ⋯ explains why Approve is unavailable. On a clear PR, Send back is disabled with the approved reason. Steps keep Done and put both response forms in ⋯. A saved Results comment makes **Send back with your comments** primary; Accept and its three follow-up actions remain in ⋯.

The full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed, including all 1,276 window tests. `docket check` returned no errors. Private Sway verified typing and clearing, the clear-PR keyboard refusal, both step forms, the Results comment, and that **Try again** invokes the chat launcher again. Paired reader paths were tested with simulated input, not a live paired host or screen reader.

[Five before/after pairs and extras](evidence/manifest.json) use normal builds at 1600 × 1000 in the same private Sway session, with the same light theme, synthetic Harbour records, and isolated Herdr and forge stubs. The [clear-PR refusal](evidence/clear-pull-tools-after.png) is in the extras. No scratch windows remain.
