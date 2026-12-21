---
id: docket-vbl
title: "Approve far pull requests from a paired window with a signed click (option B)"
type: feature
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: ["docket-4bo.12"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-18
close_reason: "Merged as pull request 352."
---

## For you
Approve a work_mac pull request from this desktop with one click, without giving agents a way to do the same: the two docket windows are paired once, each click is signed, and work_mac verifies the signature before writing its own approval record.

## Why now
Owner, 2026-12-14 (docket-q-1b583f2a2b3d15ba): "C now, build B later". C (Approve stays on work_mac; this desktop reads and sends back) is being built in docket-4bo.12. This ticket is B. It should start only after the far views have been used for real.

## Touches
- A spec first: pairing ceremony confirmed on both machines, where the key lives so agents cannot read it, what is signed (store, project, pull request URL, exact version, action id), replay and expiry, unpairing, what the far side re-checks before writing
- Then: the far `act` request for approve, verification on the far machine, a record marked as coming from a named remote window, the card and receipt wording
- The merge checks in dotfiles and skills if the record or verdict gains a field (coordinated release, as the cutover was)

## Leaves alone
- Local Approve and the single approval record as they are today
- Option A (trusting an unsigned message): not built
- Any copying of approvals between machines

## How to check
Spec: a threat list showing, for each way an agent on either machine could try to forge an approval, why it fails. Build: a far approval is accepted only with a valid proof for the open pull request at its current version; a replayed, altered, expired or unpaired request is refused and writes nothing; the far merge check allows the merge afterwards. An owner trial between two real machines closes it.

## Risk or cost
A new way for an approval to come into being is the most sensitive change docket can make. A program running as the owner on this desktop that could read the pairing key could approve; the design must keep the key out of reach of agents and say honestly what remains. Touches three repos.

## Visual change
Yes

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-15 user: From docket-4kb.13 (2026-12-15): the local pull request card's Approve and Send back now keep their place and show busy states inside the button (owner pick Progress, docket-q-f28e13346aaa8254). The remote card's action row in machines/view/pull_cards.rs was left as it is; when this ticket builds far approval it should use the same kit busy button so both cards behave alike. See builds/docket-4kb.13 report, Not converted.
- 2026-12-17 user: 2026-12-17: design round done (report builds/docket-vbl/report.md). Spec saved untracked at docs/specs/signed-far-approval.md in the main checkout (from ef424bf0) so the first build's publish carries it. Waiting on docket-q-48bf40d57af0249a (rules) and docket-q-3bfd312fd326cc96 (card).
- 2026-12-17 user: 2026-12-17: owner answered docket-q-48bf40d57af0249a: 1 yes, 2 yes, 3 yes (trusted desktop signer and protected far verifier with agents confined; one click, tracked projects, 60 s far-issued challenge, unpair stops new writes; strict remote v2 receipt beside local v1, readers first). Card pick pending: docket-q-3bfd312fd326cc96.
- 2026-12-17 user: [instruction 265ad1d99ebd] Owner (owner-chat, 2026-12-17, from my_mac): "i'd like to be able to approve prs too". Target: docket-vbl. Change: approving another machine's pull requests must work in any paired direction, not only desktop to work_mac. The first real use is my_mac approving the desktop's docket, skills and dotfiles pull requests, with the approval recorded on the desktop, where merges are checked. Keep the rules he answered in docket-q-48bf40d57af0249a. Apply the card he picks in docket-q-3bfd312fd326cc96 (open) whichever machine is far, naming the real destination machine on the card. If the work_mac-only framing in the spec or mockups changes anything he decides, ask again rather than assume. Constraints: the merge guard still checks only the desktop's own approval record for the current head; my_mac gets no repo copy (docket-jm4).
- 2026-12-17 user: 2026-12-17: scope per instruction 265ad1d99ebd: any paired direction; first real use is my_mac approving the desktop's docket, skills and dotfiles pull requests, recorded on the desktop; card names the real destination machine. The spec at docs/specs/signed-far-approval.md must be generalised from desktop->work_mac before building.
