# docket-xw3 decision research

## Recommendation

Keep the CLI and window, and first block accidental owner commands, remote window decisions and direct store edits in Claude and pi. This adds no owner steps but cannot prove authorship under a shared account or satisfy dot-v8o's ban on agent-editable authority. If readers must reject fabricated approvals, require an isolated signer, protected verification and replay protection before relying on them.

Note: `notes/2026-12-13-research-owner-identity.md` in `/home/rpmessner/dev/utils/docket-ownerid`.

## Draft owner question, not submitted

Ticket: docket-xw3. Kind: single choice. Title: What should Docket guarantee about owner actions?

Should we guard against agent mistakes first, or require independently verifiable answers and Go marks now? A guard keeps your CLI and adds no prompts, but a determined process sharing your account could still fabricate approval. The planned lint hook needs stronger proof unless you revise its requirement.

- A. Guard Claude and pi first. Keep records explicitly unverified and leave the stronger lint requirement open. Recommended.
- B. Require verified decisions now. Design isolated signing, per-action review or hardware touch, and protected readers before relying on approvals.
- C. Keep the standing rule alone. No new checks or proof.

Evidence: `notes/2026-12-13-research-owner-identity.md`.

## Delivery

Ticket commit `bab18aaa92eec2fb8677bc68b8dd7e2cc3854add` followed by note commit `c6cf9766817ffa18c8764e1e9937e485f22c62c1` on `docs/docket-xw3-owner-identity`. Both commits passed hooks. `docket check --all` and `docket check` valid, `scripts/gate.sh` exited 0, worktree clean. No code changes or live owner actions.
