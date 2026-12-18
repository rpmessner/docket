# docket-vbl · signed approval design round

**Recommend Destination.** The button says where the approval will be recorded, even if the reader skips the surrounding text. Panel repeats the destination and short head in a separate section. Neither is wired to an action.

## Changed

Branch `design/docket-vbl-signed-approve`, worktree `~/dev/utils/docket-vblround`. Spec `docs/specs/signed-far-approval.md` at `ef424bf05f1ff90991ca678ecc3bcf865190d0d4`. Disposable test-only render and studio fixture `6d96722eed473126f0bd4ec492331a59e8bdfef2` (do not integrate this commit). No production feature, ticket edit, external guard edit or push.

B is the owner's choice. Pair two trusted windows once. On click the desktop signs a far-issued challenge bound to the exact reviewed pull and action. Only work_mac verifies, rechecks GitHub and design evidence and publishes. No approval moves between machines. Replay, expiry, changed inputs and revocation fail closed. The threat list explains why the key alone is insufficient: unrestricted same-user agents could manipulate input, call a signer or simply replace today's unsigned local file. Keep approval local until both machines demonstrate separation.

## Decisions pending

Technical round `docket-q-48bf40d57af0249a`, recommendations:

1. Require protected windows, non-exportable keys, isolated agents, protected far verifier, legacy records and merge authority. Retain C if the platform cannot enforce it.
2. One click, tracked projects only, 60-second challenge. Far revocation stops new commits, not already saved receipts. Local offline removal cannot cancel an in-flight proof.
3. Strict paired v2 receipt at today's key; keep local v1 and exact v1 six-key verdict. Pause merges, stage dual readers, compare both guard paths plus closeout/queue, enable verifier then desktop. Roll back writers first, retain readers. No seventh field for guards to reject.
4. Separate picture question filed by coordinator: Destination or Panel. Further pairing and recovery UI needs a pictured review. No production work until decisions and trust probes.

## Design pack

### Data

No database migration or backfill. Today: strict v1 owner/window receipt per URL/head, separate far action book (from `docket-core` pull/receipt and remote/actions at `82313335`). Proposed additions green, changed reader amber; no second approval record. Disabling issuance is reversible; deleting historical verification keys is not.

```mermaid
flowchart LR
  Local[Local window] --> Slot["One URL/head receipt: v1 or new v2"]
  Pair["New protected pair history"] --> Verify["New far verification"]
  Journal["New challenge and consumed ID"] --> Verify
  Verify --> Slot --> Show["Dual reader, same v1 verdict"]
  Show --> Guards[Dotfiles and closeout]
  classDef added fill:#acf2bd,color:#111
  classDef changed fill:#ffdc88,color:#111
  class Pair,Journal,Verify added
  class Slot,Show changed
```

### State

Now: `machines/view/pull_cards.rs` at `82313335` always disables remote Approve. There is no approval machine. Existing Send back uses the independent `machines/action.rs` table; no changes to it.

```mermaid
stateDiagram-v2
  [*] --> Disabled
  Disabled --> Disabled: read another far pull
```

Proposed: all states below are new. One pairing epoch and one click attempt, projected from `.pi/model/checked/chart.mmd` in the worktree. Rerun there from `.pi/model`: `nice -n 19 env JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=4 ~/.agents/skills/statechart/scripts/statechart Click.tla --config Click.cfg --view view.mjs --out checked`. TLC: 31 states, 86 steps, 47 same-label steps hidden. OneWrite, OnlyOwner, NoFalseSuccess, ReadyPaired and NoDeadlock held. No counterexample. Invalidation abstracts head change and expiry. Both confirmations, authentic input, replay refusal and atomic publication are assumptions, not proofs of the implementation. Re-enrolment and refresh start new instances. Formal check recommended: preserve at most one authorized write per click through crashes and revocation; `create-formal-verification-skill` can compare to the eventual implementation.

```mermaid
stateDiagram-v2
  direction LR
  state "At the same time" as all {
    state "Pairing" as r0 {
      s0: Off
      s1: Compare
      s2: Paired
      s3: Revoked
      [*] --> s0
      s0 --> s1: start pairing
      s1 --> s0: cancel
      s1 --> s2: both confirm
      s2 --> s3: far revokes
    }
    --
    state "Approval" as r1 {
      s4: Setup
      s5: Ready
      s6: Busy
      s7: Unknown
      s8: Receipt
      s9: Refused
      [*] --> s4
      s4 --> s5: both confirm [when Compare]
      s5 --> s4: far revokes
      s5 --> s6: owner clicks
      s6 --> s7: reply lost
      s6 --> s8: verified receipt
      s6 --> s9: verified refusal
      s7 --> s8: verified receipt
      s7 --> s9: verified refusal
    }
  }
  classDef added fill:#acf2bd,color:#111
  class s0,s1,s2,s3,s4,s5,s6,s7,s8,s9 added
```

### Flows

```mermaid
sequenceDiagram
  actor Owner
  participant Desktop
  participant Far as work_mac
  participant Store
  Owner->>Desktop: Start pairing
  Desktop->>Far: Exchange committed identities and scope
  Owner->>Far: Compare and confirm both screens or cancel
  Far->>Store: Pin both confirmations only on match
  Far-->>Desktop: Signed fresh review
  Owner->>Desktop: Activate exact reviewed version
  Desktop->>Far: Request bound challenge
  Far-->>Desktop: Single use, 60 seconds
  Desktop->>Far: Signed act
  Far->>Store: Serialize with revoke and local write
  alt Revoked, expired, replay or changed review
    Far-->>Desktop: Refuse, no approval
    Owner->>Desktop: Refresh and review again
  else Live and eligible
    Far->>Store: Publish once at exact head
    Far-->>Desktop: Authenticated receipt
  end
  opt Reply lost
    Desktop->>Far: Lookup ID only, never resend
    Far-->>Desktop: Final result or remain unknown
  end
  Owner->>Far: Revoke pairing, retain completed approvals
```

### UI and evidence

Folder `~/dev/utils/docket-vblround/.pi/design/docket-vbl/`. Each URL suffix from `docket-vbl/` maps directly under `.pi/design/`. Both options cover `setup-1198`, `ready-1198`, `busy-1198`, `stale-1198`, `expired-1198`, `unpaired-1198`, `receipt-1198` in that order. Each change uses `<change>/destination.png` or `<change>/panel.png` as after. Shared before `<change>/today.png` for setup and ready only. Copy table in the spec. Per coordinator, 16-image cap: only 1198×1000 published. Earlier 658 study showed the single Decisions pane rather than the split Board; the card has more horizontal room, the messages wrap less, no alternative controls. Final populated Board captures at 1198 only.

Destination (shared before then after where supplied):

Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/setup-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/setup-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/ready-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/ready-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/busy-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/stale-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/expired-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/unpaired-1198/destination.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/receipt-1198/destination.png?raw=true

Panel (same before images, not repeated):

Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/setup-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/ready-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/busy-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/stale-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/expired-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/unpaired-1198/panel.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bf5bc7d344fba4672cddf57fac86826c1b41e03a/docket-vbl/receipt-1198/panel.png?raw=true

## UX critique

- Severity 3, composition and recovery, fixed: long Destination notes clipped in the split pane. Stack them below the button. Shortened busy note to keep the kit progress button in its original slot. Expiry now names the request, not a saved approval.
- Severity 2, discoverability: setup and unpaired explain why Approve is unavailable but cannot initiate pairing. Keep local fallback explicit. Review the entry to pairing separately before shipping.
- Severity 1, density and hierarchy: Panel repeats the machine and head and puts an extra rule between review and click. Prefer Destination's single primary action. Panel is better if the owner wants the short head repeated at the button.
- Typography consistent with surrounding native card; no new type scale. Colour and affordance: disabled labels are dim, but reasons are separate readable text. Busy uses progress plus text; receipt replaces the button. No reliance on colour alone. No brand document found. Static captures do not test focus, motion or alternative themes.
- Existing Board fallback reported to coordinator: `machines/view/tickets/board.rs:134` returns None below three identified epic tiles per project. `machines/view/tickets.rs:243,356,451` then shows the earlier search, filters and empty text inside the new split shell. No product fix here.

## Review notes and verification

Against `8231333585d7a0eda8b82ee639f8e8f96e7611d2`:

- Standards: mockup field and render branch test-only; existing kit and `Request::Shot`, no custom signer or production handler. Fixed formatting. No open critical or important code findings.
- Spec: replaced empty Board with the six-epic studio fixture and matched the demo URL to the project. All seven states per option, revised image limit observed. No installed feature or owner decision inferred.
- Risk: old readers reject new sibling formats; replay and unpair need atomic publication and recovery, and unconfined agents could bypass the whole scheme. Documented mandatory reader-first deployment and isolation gate. No live persistence, wire, shared config or concurrency changed. Platform feasibility, real two-machine trial, guard comparison and fault tests remain production prerequisites, not results of this design round.

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_MACHINE_SHOTS=<fresh absolute directory> cargo test -p docket-window --lib --locked signed_study -- --ignored`: 1 passed, 0 failed. Earlier rerun into an existing folder failed AlreadyExists; fresh output passed. `far_pull_card`: 1 passed, 0 failed. ImageMagick: 16 at 1198×1000. All 16 matched the pinned Git blobs byte-for-byte. `cargo fmt --all --check` and baseline `git diff --check` clean. Main checkout `docket check`: valid, zero errors, four existing warnings. No full product gate requested. Mermaid CLI absent; syntax reviewed manually. Terminals t2f7, t2f9, t2fb exited; no agents, live scratch windows or terminals left running.
