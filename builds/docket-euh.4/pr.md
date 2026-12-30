## Summary

Review desk cards get one filled button. Chat and ⋯ sit at the left of the footer, and the decision sits at the right: your pick B.

```text
card footer:  [chat] [⋯]  ...........................  [one filled button]
  question   Accept -> Send answer once you type; recommendation, Ask for more evidence, Not now in ⋯
  pull       Approve on a clear pull request; with blockers Send back is filled and ⋯ says why Approve is unavailable
             on a clear pull request, ⋯ shows Send back dimmed: "Send back is available when there are blockers"
  step       Done; Done with a result and Cannot do in ⋯
  results    Accept -> Send back with your comments once you comment
  chat       a failed chat says what happened, with Try again
```

Tickets: docket-euh.4
Design: docket-euh.4 docket-q-f9238c68f19c1039 bd5b5fd5ea79017e0a2ae7290e62c97c718930a384dbcaffc4bb3e6fbdc129b2 B: chat and ⋯ at the left, the filled button at the right
Visual change: docket-euh.4/question-action: Accept gives way to Send answer once you type; the other answers move into ⋯
Visual change: docket-euh.4/pull-action: Approve stays filled on a clear pull request; with blockers Send back is filled and ⋯ says why Approve is unavailable
Visual change: docket-euh.4/step-action: Done stays filled; Done with a result and Cannot do move into ⋯
Visual change: docket-euh.4/results-action: Accept is filled until you comment, then Send back with your comments takes its place
Visual change: docket-euh.4/chat-status: the chat icon sits by ⋯, and a failed chat says what happened with Try again

## Try it

Rebuild and relaunch the window. In the Review desk, open a question, type an answer and clear it: Accept becomes Send answer and comes back. Open a pull request with conflicts: Send back is filled, and ⋯ says why Approve is unavailable. Comment on a results document: the button becomes Send back with your comments.

## Evidence

Captured: 2cfa9a1fcd1b6abc839317394526fd7cca075738 7a4214de3d373be00ae2a35f0cf67eb5dc0a0549

Both sides come from regular builds in a private Sway session at 1600 × 1000, with a made-up harbour project and the same isolated endpoints.

| Change | Before | After |
| --- | --- | --- |
| docket-euh.4/question-action | ![before](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/question-action/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/question-action/build-after.png?raw=true) |
| docket-euh.4/pull-action | ![before](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/pull-action/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/pull-action/build-after.png?raw=true) |
| docket-euh.4/step-action | ![before](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/step-action/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/step-action/build-after.png?raw=true) |
| docket-euh.4/results-action | ![before](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/results-action/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/results-action/build-after.png?raw=true) |
| docket-euh.4/chat-status | ![before](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/chat-status/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/chat-status/build-after.png?raw=true) |

More states, after:
- Typed answer with ⋯ open: ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/question-action/build-question-tools-after.png?raw=true)
- Blocked pull request, why Approve is unavailable: ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/pull-action/build-blocked-pull-tools-after.png?raw=true)
- Clear pull request, Send back dimmed (your answer to docket-q-a63a79d5e738ec1b): ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/pull-action/build-clear-pull-tools-after.png?raw=true)
- Step menu: ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/step-action/build-owner-step-tools-after.png?raw=true)
- Results with no comments: ![after](https://github.com/rpmessner/docket/blob/ac4f169c1bf543dc69e537590b6e7f089bd9c979/docket-euh.4/results-action/build-results-without-comments-after.png?raw=true)

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the final commit, with all 1,276 window tests passing.
- In the private session, typing and clearing an answer, the clear pull request's keyboard refusal, both step forms, a results comment and chat's Try again all worked. Paired-machine paths were checked with simulated input, not a live paired machine.
- The merge with #667 keeps the ticket footer's menu opening above-right and the Review desk's above-left, through the same shared control.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

Only where the Review desk's buttons sit changes; what each answer records is the same. docket-8xg.3 (Triage) and #663 (Home) touch nearby window code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
