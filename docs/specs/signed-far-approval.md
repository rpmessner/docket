# Approve a pull on work_mac from this desktop (docket-vbl)

> Retired by `docket-tec` and `docket-v33`. This spec records the former design, not current commands.

Design proposal, not an enabled capability. Until the trust boundary is demonstrated, approve in the window on work_mac.

## Goal

After pairing two windows once, the owner can approve the open version they reviewed with one click here. Only work_mac can publish the receipt its merge check reads.

## Why

Reading the pull and sending it back already work across machines. Switching desktops just to approve is costly. A command that says “owner” would also let an agent approve. A signature proves use of a key, **not** a human click: who can use the key and who can write the record matter as much as the signature.

## Non-goals

No unsigned route, approval sync, GitHub review, merge button, queued click, automatic resend, new question kind or second approval store. No change to local Approve, Send back, design approval, merge pins or watch-only policy. No claim of security against an administrator, compromised trusted window or unrestricted code running with the owner's authority.

## Decisions

1. **Owner: B** (docket-q-1b583f2a2b3d15ba). Pair the windows and sign the click. A design pick, Go, chat, CLI role, far action result or delivery notification cannot authorize a merge. The following details are proposed, not authorization to ship.

2. **Agent proposal: require separation on both machines.** Run the trusted installed window in the owner's protected graphical session. Run agents and their descendants in a separate OS security domain with only scoped checkout and reviewed transport access. Protect the session, launch configuration, trusted executables and libraries, signer, store roots and parents, Git/config resolution, verifier, hooks and GitHub credentials from them. No agent access to input injection, accessibility control, debugger/process memory, session bus, compositor control, inherited handles, writable startup files, replacement binaries or arbitrary owner-shell execution (including through Herdr on either host). Isolate repo-controlled code from the verifier; do not run checkout hooks or helpers with its authority. A separate UID alone is insufficient if it can still reach those services. The merge enforcement boundary also requires that agents cannot use independent merge credentials.

   Use a fresh asymmetric signing key per directed pairing per end. Generate and use it inside a non-exportable platform key provider restricted to the trusted principal (candidate: TPM-backed key on Linux, Secure Enclave on Mac; P-256 ECDSA/SHA-256). No shared secret, private key file, env var, forwarded signing agent or general signing RPC. Only the protected UI's direct activation path can request a desktop approval signature, never CLI, control socket, simulated input or background refresh. A protected far service owns challenge issuance, verification, publication and authenticated replies; ordinary `act` is just transport. Store public pins, names, epochs, revocations and action journal under protected authority outside Git. Protect **existing v1 files too**, including against replacement through a writable parent; trusted local writes must continue to work. Require a positive deployment check of isolation and provider policy on both ends; otherwise do not advertise signing. No assertion that either current machine meets this. A plain keyring, 0600 or a hook is not this boundary.

3. **Agent proposal: pair in person, in one direction.** In trusted windows on both hosts choose the peer and confirm the direction `home_pc → work_mac`, tracked store and allowed project(s). Exchange fresh public keys, random 256-bit nonces, stable endpoint IDs and scope. Commit to each contribution before revealing either (SHA-256 over domain, role and canonical contribution); require proof of possession over the ordered complete transcript. Both windows display the same grouped fingerprint (first 128 bits of a domain-separated SHA-256 transcript hash), role, names and scope. Compare on the two actual screens, not in chat. Both must explicitly confirm that exact transcript within two minutes; exchange signed confirmations and require both before enabling. Cancel, mismatch, timeout or changed transcript discards provisional keys; no trust on first use. Never silently replace a pin. Peer labels are constrained display names from the pairing, not caller-supplied identity. A route rename, new installation, changed scope or recovery requires a new ceremony and epoch. Reverse direction is not granted.

   Stop locally at once on disconnect from trust (disable signing and destroy that key). Send an authenticated revocation before key destruction when connected; if not acknowledged, show revocation pending and require completion at work_mac. At work_mac the owner can revoke independently. Serialize revocation with final publication: if revocation wins, invalidate the epoch and pending challenges; if publication wins, the completed approval remains. Offline local deletion cannot recall a proof already in flight. Never reuse an epoch; retain verification history for committed receipts, not signing power. Lost keys require far revocation, not restoring exported keys.

4. **Agent proposal: authenticate the review too.** Negotiate a separate signed-approval capability; legacy overview, `approval_version`, image and fix versions are not proof. Use the existing far store identity, project key and action ID shapes. Only a unique tracked checkout with matching canonical GitHub origin qualifies. The far service signs a fresh snapshot including target, full head, base name and OID, branch, title, body, changed files, draft/open status, checks, conflicts, current approval and applicable design inputs/results (ticket marks, current proposals and picks, capture identities and content digests). Compute a dedicated review version as SHA-256 of this canonical snapshot; exclude clocks and transport metadata. Verify the signature, endpoint, scope and correspondence with what is rendered, including displayed image bytes, before enabling. Never sign based on an unsigned listing, untrusted approval flag or hidden substitution. Unknown or missing required evidence blocks approval. Keep the [design review rules](design-approval.md#pull-request-review), including visible reasons and access to captures. If the far view cannot present equivalent evidence, keep that pull local-only until reviewed UI exists.

5. **Agent proposal: one fresh owner activation.** Freeze the reviewed identity at activation; no moving a press to a replacement card. Disable re-entry. Generate a random action ID. Request a far-signed single-use challenge for that identity and ID. Verify the pinned far signature and exact match before signing. The far service stores the challenge with a 60-second monotonic deadline from issuance, invalidates outstanding challenges on restart or clock uncertainty, and checks again at publication. Expiry applies to the request, never to a saved approval.

   Extend far `act` only for `op=approve_pull`, `v=1`, `store`, `project`, `target` (canonical HTTPS pull URL), `version` (review digest), `id`, and strict `args` containing `head` (40 lowercase hex), `challenge` and `signature`. Challenge contains protocol `docket-approve/1`, both endpoint key IDs (SHA-256 of canonical public keys), pair transcript ID, epoch, random 256-bit nonce, issue and expiry UTC, and the identical outer operation fields plus head, signed by work_mac. Desktop signs **every** request field except its own signature, including the far signature. Domain-separate each message type and direction with a fixed ASCII prefix and NUL before RFC 8785 JSON bytes. Use fixed-width 64-byte low-S P-256 signatures, unpadded base64url, one canonical encoding. Bound size before parsing; reject duplicate, unknown, missing, noncanonical or ill-typed fields, mismatched copies, other versions and operations. No cross-use of pairing, review, challenge, outcome or click signatures. Do not log proofs or persist retryable signed requests on the desktop.

6. **Agent proposal: one winner on work_mac.** Authenticate before reserving. Resolve authority from protected configuration, not a supplied path. Compare all fields with the issued challenge, active pins and journal. Under a consistent lock order (pair → store action book → main checkout → receipt directory), serialize with unpair, other actions and local publication. Reserve ID, nonce and request digest durably before side effects. Unlike generic duplicate handling, replay of approval is refused, never a new success. A different digest for the ID is also refused. Reject ordinary unsigned `act` even when a caller knows the ID. No invalid proof can consume another request's reservation.

   Re-read live GitHub URL, OPEN, head and all review inputs under the publication checks; re-resolve project/store, recompute version and apply current local eligibility and evidence checks. Fail closed on draft, conflicts, blocked checks, ambiguity, stale data, unavailable dependencies, existing approval or failed comparison. Recheck expiry and pair immediately before committing. Publish one staged, synced, no-clobber receipt using existing locks and key; sync the directory before reporting success. Record completion durably. Refusals write **no approval**; consumed reservations may retain denial metadata. A crash after reservation burns the attempt. Recovery under the same locks matches the durable receipt by ID and digest before reporting success; if absent retire it without executing, if uncertain stay unknown. Retain replay tombstones through epoch retirement; retired epochs cannot receive writes. Never prune verification history needed for existing receipts.

   Sign status replies including endpoint, store, project, pull, head, version, action ID, digest, outcome and a fresh query nonce. Lost reply: query by ID, never resubmit; an absent lookup alone cannot exclude an in-flight write. Require a final denial or atomic retirement/expiry and receipt check before offering another click. Ignore late or mismatched responses. Refresh the live row before showing current approval. A push after the last GitHub read can race publication: the receipt is only for the old head. No local lock freezes GitHub. The live verdict and server pin stop that approval transferring to the new head. As today, later body-only changes do not revoke an existing receipt.

7. **Agent proposal: one record, unchanged guard output.** Keep strict local v1 `{version:1,pull,head,by:"owner",source:"window",at}` unchanged. At the same URL/head key allow a disjoint strict remote v2 `{version:2,pull,head,by:"owner",source:"paired_window",at,window,proof,seal}`. `window` is the paired sender name, `at` the far acceptance time in UTC, `proof` the verified signed request, `seal` a far signature over all other fields in the receipt domain. Never copy a record. Validate both signatures, historical pairing and scope at commit, protected journal binding and exact key, name, acceptance time and challenge interval on read. Do not re-test current pairing or wall-clock expiry for an already committed proof. Recover incomplete journal commits before allowing; missing trust history, tampering, mixed schemas, bad siblings or unsupported versions fail closed. Keep historical public keys through rotation. The far view may expose verified provenance, not raw proof. A duplicate, pending journal item or success toast is not a receipt.

   `docket pull show URL --json` still emits **exactly** `version:1,pull,head,approved,approved_at,reason` as in the [guard contract](pull-approval.md#contract-for-the-guards); only `true` with `owner_approved` for the exact live open head permits consideration. No seventh field, new reason for success or provenance in stdout. Dotfiles `merge-approval.py` and skills `closeout.py` both reject extra keys; both currently tolerate absent timestamp in some modes, but queue ordering needs it. Always emit it (null on denial). Neither guard reads receipt bytes. No policy change required in either repo; keep tracked-only resolution and immediate `--match-head-commit` enforcement.

   **Release order:** keep signing off and pause merges during cutover. First stage v1+v2 readers everywhere including installed CLI, window, far service and sibling scans, with writers disabled for v2. Run both guards' compatibility fixtures and verify-merge including shell/Pi, plus separate closeout/queue tests against these readers. Deploy any required guard compatibility fixes together before enabling writers. Then enable the far verifier, then paired desktop capability only after isolation checks and an owner trial in a disposable repo. Mixed versions stay read-only for approval. On rollback disable issuance and signing, revoke, drain/retire and pause merges; retain dual readers and protected history. Old readers may reject an entire pull on a v2 sibling. Never downgrade receipts to v1, erase them to unblock or fall back to questions. Resume only after both guard paths agree.

## Pairing transport operations (docket-6sw)

The owner accepted this round in `docket-q-15bc8171a5fabe2e`, with the existing sheet wording.

The approving window initiates the exchange through the selected Herdr route. A fixed `docket remote pair --json` command forwards typed messages to the live recording window's protected pairing endpoint. The command is a courier: it has no keys, cannot sign either confirmation, and cannot simulate a click. Do not add pairing to `act`, accept `--owner` as proof, or expose any approval operation here. Both windows require their local Rule 1 gate and key provider. Production remains closed, including capability discovery. No agent or generic window automation endpoint can grant local consent.

Use the recording snapshot's `store` and opaque tracked project keys (`kind: repos`), never paths or display labels as authority. Each window gets its own name and stable endpoint ID from protected deployment identity, not the invocation environment, the other window or a Herdr alias. The two `PairContribution`s bind the names, IDs, keys, scope and roles into the compared transcript. The protected window reads `name` and `endpoint_id` from `identity.json` in its signed-approval trust root. A name is not proof of identity before comparison. Keep the selected route's Herdr machine/session identity fixed and check it before requests and after replies. A changed route aborts the in-flight exchange. If trusted local identity is unavailable, fail closed rather than pinning a fallback label.

### Wire version 1

Request: `{v:1, op, store, body}`. Reply: `{v:1, op, store, result}` where `result` is `{status:"ok", body}` or `{status:"refused", code}`. Refusal codes are fixed (`unavailable`, `invalid`, `scope_changed`, `busy`, `inactive`, `exchange_conflict`, `cancelled`, `expired`, `revoked`); no remote error strings in the sheet. Check the exact operation, store and exchange identity on replies. Strict typed objects reject duplicate, missing, unknown or wrong-type fields and versions. Cap decoded messages at 16 KiB, at most 32 distinct sorted project keys of at most 128 bytes each, and one live incoming exchange per recording window. Use canonical lowercase SHA-256 hex for digests and the existing strict encodings for contributions, proofs and nonces. Server-generated IDs and deadlines are not client input. Do not log full payloads or store provisional key material in a file.

Only the approving side sends these operations. The recording owner sees incoming state through its own window and confirms or cancels there, not through a reverse remote command. `session` is a fresh random nonce for the life of the recording pairing endpoint; `id` is a fresh approving-side random nonce for one attempt. The pair `(session,id)` names one immutable attempt, not an authorization to pin. The `store` must match the live recording store on every operation.

| `op` | Request `body` | Success `body` and effect |
|---|---|---|
| `hello` | `{}` | `{session,recording_endpoint_id}`. Available only with a live, enabled recording window. Old or disabled peers cannot pair. |
| `offer` | `{session,id,projects,approving_commitment}` | `{session,id,recording_commitment,epoch,created_at}`. Resolve the exact tracked scope and allocate a recording epoch. Store the commitment and deadline before replying. Do not reveal either contribution yet. |
| `reveal` | `{session,id,approving_contribution}` | `{session,id,recording_contribution,recording_possession}`. Check the approving commitment before revealing. Both sides build the same ordered `PairTranscript` using the recording epoch and time. Check the recording commitment and possession before proceeding. |
| `possess` | `{session,id,transcript_id,approving_possession}` | `{session,id,transcript_id}`. Check approving possession. The recording sheet may now offer the code. The approving sheet may offer it after this reply. |
| `status` | `{session,id,transcript_id}` | `{session,id,transcript_id,state,recording_confirmation,decision}`. State is `compare`, `confirmed`, or `committed`; confirmation and decision are null until present. No write. A confirmation by itself is not a commit. |
| `commit` | `{session,id,transcript_id,approving_confirmation}` | Same shape as `status`. Accept only the explicit approving click's signature for the live transcript. If recording consent is absent, retain the verified approving confirmation and report `compare`. The second consent can commit; it must verify both possession proofs and both confirmations, scope, expiry and the absence of an active pin to replace. |
| `cancel` | `{session,id}` | `{session,id,state}` with `state:"cancelled"`. Discard a live pre-commit attempt and destroy its provisional key. A committed attempt is not cancellable; use `status` to resolve it. |
| `revoke` | `{notice}` using the existing `RevocationNotice` | `{transcript_id,epoch,acknowledgement}`. Match the historical record and verify the approving signature; serialize at the existing recording pairing lock with approval publication. Retire the epoch and destroy the recording key. Return an authenticated acknowledgement only after local revocation and key deletion succeed. |

A commit decision is a signature by the recording key over `{v:1,store,session,id,transcript_id,epoch,accepted_at}` in the separate `docket-pair-committed/1` domain. Do not serve it until the recording pin is durable. A revocation acknowledgement signs `{v:1,store,transcript_id,epoch,notice_digest}` in `docket-pair-revoked/1`; prepare it before destroying the key, and release it only after success. An approving window verifies the acknowledgement using its pinned recording key. It disables signing and destroys its own key even when the recording acknowledgement is missing; then revocation remains pending. Recording can also revoke locally. Keep historical public keys, not signing keys. A provider error is not proof of deletion. With no verified hardware provider, refuse deletion and report that the platform cannot attest destruction. The existing `docket pull unpair` command still returns the revocation record and prints the deletion warning on stderr. Use the provider that generated the key in the scratch proof.

### State table and race rules

| State | Accepted event | Next state / effect |
|---|---|---|
| Idle | Valid offer | Offered; reserve the ID and epoch, commit to the recording contribution, arm deadline |
| Offered | Valid reveal | Revealed; resolve transcript, return recording contribution and possession |
| Revealed | Valid approving possession | Compare; make the transcript available to the recording sheet |
| Compare | Approving click proof only / recording click only | Approving confirmed / recording confirmed; retain the verified consent in memory |
| Approving confirmed | Recording click before expiry | Commit; verify both consents and pin at the recording lock |
| Recording confirmed | Approving click proof before expiry | Commit; verify both consents and pin at the recording lock |
| Commit | Durable recording pin | Committed; release authenticated decision |
| Offered / Revealed / Compare / Either confirmed | Cancel, mismatch, changed scope, or deadline | Aborted; destroy provisional key, retain terminal ID, no new pin |
| Committed | Authenticated status received at the approving window | Approving window verifies the exact decision and pins once with its own key |
| Committed | Valid revoke or local recording unpair | Revoked; disable signing and revoke under the pairing lock, destroy key |

Other state/event pairs refuse without mutation. Implement total pure transitions with `docket-fsm`; perform I/O outside the table. Serialize the recording decision with cancel, expiry and duplicate messages. The first offer sets a monotonic deadline at 120 seconds; no request or poll extends it. The approving side uses a conservative monotonic deadline starting before the offer. Recheck the deadline before recording publication. Expire on endpoint shutdown and fail closed on clock uncertainty. Allow exact repeats for completed stages of a live attempt without repeating side effects. A changed repeat refuses. Keep bounded terminal IDs for the endpoint session; if the budget fills, refuse new offers rather than permit ID reuse. A new endpoint session rejects old messages. Retain immutable committed decisions for bounded status recovery; never drive a pin from a status request on the recording side.

Cancel or timeout before the recording decision wins means **neither** side pins. An attempt can consume an epoch even without producing a pin. Once the recording pin is durable, expiry or Cancel cannot undo it; that is unpair, not cancellation. The approving window keeps today's Waiting wording while it resolves a lost final reply with `status`, not a fresh offer or new consent. It releases the provisional key if the decision is still unknown two minutes after the comparison deadline. Independent trust stores cannot publish atomically across a crash or partition. If the decision cannot be recovered, the recording window may have a pin while the approving window has none; do not claim either rollback or success on the approving window. Revoke on the recording machine before re-pairing. Keep the existing sheet and copy; do not add a new displayed state without a design decision.

### Check in scratch

Run both production exchange adapters over the far command boundary with two scratch identities, separate trust roots and a key provider per end. Open the gate only in that test. Check matching displayed codes and names, no pin after either single confirmation, and matching pins after the second. Cancel or expire each side before decision and verify both trust stores stay empty. Check strict parsing, stale sessions and route/store/scope changes, replay and losing a commit reply. Check unpair by asserting the original key handle cannot sign on each revoked host, not just by reading the trust status. No approval or merge policy change and no real hardware-deletion claim from this test.

## State and card copy (proposed)

| State | Event and guard | Next / effect |
|---|---|---|
| Off | Start in both windows | Compare transcript |
| Compare | Both confirm same live transcript / cancel or mismatch | Paired / Off, discard |
| Paired | Local stop / far revokes | Stop signing immediately / epoch revoked at far lock |
| Setup | Paired, authenticated fresh eligible row | Ready |
| Ready | Owner activates unchanged card / trust lost | Busy, challenge and sign once / Setup |
| Busy | Verified commit / refusal / reply lost | Receipt / Refused / Unknown |
| Unknown | Authenticated final lookup | Receipt or Refused; otherwise stay Unknown |
| Refused | Explicit refresh and re-review | New Ready attempt only if eligible, otherwise Setup or blocked |
| Receipt | New head | New review, no inherited approval |

Other events refuse without a write. Revocation in Busy or Unknown must resolve the race, not imply failure. Each attempt has at most one receipt. Only Ready permits activation. Only a verified current receipt shows success.

Both studies use the same seven states. Destination puts `Approve on work_mac` in the button. Panel puts `Approval on work_mac · a41bc27` above `Approve` and adds `Saved on work_mac` to success. Both keep the kit busy button in place.

| State | Visible text |
|---|---|
| Setup | Pair both windows to approve here. You can still approve on work_mac. |
| Ready | Paired with work_mac |
| Busy | Approving… / Checking a41bc27… |
| Stale | Version changed on work_mac. Refresh and review the new version. |
| Expired | Request expired. Refresh and approve again. |
| Unpaired | Pairing ended. Pair both windows again or approve on work_mac. |
| Receipt | Approved from home_pc · a41bc27 · 14:32 UTC |

No pulls: keep today's empty list. Offline, old peer or incomplete review: no activation. Unknown: “Checking whether work_mac saved your approval…” with refresh, not retry. Pairing screens, partial-evidence and recovery states need their own pictured review before implementation.

## Threat list

| Attempt by an agent on either host | Why it fails under the proposed boundary / remaining risk |
|---|---|
| Read the key from Git, logs, backups, memory or the peer | Only public pins travel. Non-exportable per-pair keys and process isolation are required. Hardware alone does not prevent misuse as a signing oracle. |
| Invoke the signer, inject a click, change the app or pair an agent key | Protected session and executable, no automation path, both trusted screens compare commitments and confirm possession. A fooled owner or compromised trusted session can still authorize a bad pull. |
| Substitute a route, fake the review, alter a field, relay to another project or forge an outcome | Mutual pins, authenticated rendered snapshot, typed domains and complete target binding. A relay can delay, suppress or deliver a genuine still-valid click once. No availability guarantee. |
| Replay after loss, reboot, concurrent delivery, expiry or re-pair | Single-use challenge and journal, monotonic deadline, restart invalidation and new epoch. Journal rollback or machine cloning breaks the assumption: disable and re-enrol after restore. |
| Approve a changed head, base, body or design | Recompute inside publication, exact URL/head, live verdict and GitHub pin. No atomic transaction with GitHub; later non-head changes retain today's semantics. |
| Race unpair or a local approval | Shared publication locks and no overwrite. Revocation is effective at the far lock, not at an offline desktop. Existing decisions survive. |
| Forge a local v1 file, swap directories, replace CLI/guards or bypass them | Isolation must also protect legacy writers, storage and merge authority. Today's v1 validates shape, not authorship. With arbitrary same-user writes or direct GitHub access this is **not solved** by signed clicks. Keep B off in that deployment. |

## Acceptance checks and verification plan

- Baseline: unsigned approval is refused. Prove that remains true with a paired peer. From real agent domains on both platforms demonstrate denied key use, synthetic activation, pairing, store replacement and unauthorized publication using disposable fixtures. Failure blocks rollout.
- Use real far `act` through scratch stores and fake GitHub, independently generated cross-platform vectors, and the real receipt reader. Mutate every signed field and operation, substitute a peer, swap displayed evidence, change head/body without changing the other, close the pull, remove trust, expire at the boundary, race two deliveries, local approval and unpair in both orders. Verify zero new approval files on refusal; exactly one on success. Crash at each durable boundary and lose responses. Never count a resend as success.
- Compare local v1 verdicts byte-for-byte before and after. Exercise valid, corrupt, stale and mixed sibling v2 fixtures through both installed guards and queue, watch-only refusal, exact pin versus a push, no fallback and rollback. Compare old peers. No live merge needed for negative tests.
- Owner trial on two real machines: compare, pair, review a disposable open PR, click once, inspect remote provenance, verify the far pinned check permits it and no local approval exists. Push, see refusal, revoke, verify an in-flight refusal and try local Approve. Check both widths, reduced motion and keyboard focus. Only the owner closes the trial.

## Ask-first boundaries

Owner approval required for the isolation model and deployment cost, scope and timeout, revocation semantics, schema and rollout, pictured card and any further UI. If one-click separation cannot be demonstrated, retain local-only approval and ask before substituting per-click hardware confirmation. No guard weakening.

## Left to the builder

Provider bindings and OS confinement mechanisms subject to those probes, parser limits and lock timeouts, test harness and error plumbing. Keep cryptography in reviewed libraries and effects outside the state tables.
