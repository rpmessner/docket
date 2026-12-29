# Review: docket-e7x.6 (Mac unwind section over the linker limit)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-e7x.6/report.md`, head `585edeb1cbd15644fb272e21fd3fc6a7d074046d`.

Accepted, pending the Mac check.
- **The fix:** `scripts/mac/check.sh` sets `CARGO_PROFILE_DEV_OPT_LEVEL=1` on Darwin only, and test inherits it. Release and Linux are unchanged, and warnings are still denied. The protected edit was approved in docket-q-d4adc48d7aa596c4. `docs/specs/macos.md` documents the opt-in for direct cargo commands.
- **Evidence:**
  - On Linux, the linked window lib-test `.eh_frame` goes from 12.9 MB to 6.7 MB.
  - A Darwin object probe shrinks the section the same way.
  - The script assertion passes on simulated Darwin and Linux.
  - The gate passed at the head.
- **Not proven:** that ld64 accepts the full Mac binaries.

Open before publishing:
- The branch was pushed at 585edeb1, and the Mac check was requested from work_mac/t28: `scripts/mac/check.sh --full` with exit 0, no unwind warning, and both window test steps passing.
