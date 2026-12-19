# Rule 1 on the desktop and my_mac (docket-sh3)

Draft for owner approval. Nothing changes on either machine until it is approved; every change on my_mac is asked first.

## Goal

Signed far approval (docket-vbl, [signed-far-approval.md](signed-far-approval.md)) switches on for one direction, my_mac approving pull requests the desktop records, because both ends meet rule 1 of docket-q-48bf40d57af0249a: agents can't reach the signer, the approving window or the approval store.

## Why

Approving from my_mac saves switching machines. Today every agent on the desktop runs as the owner (uid 1000), so an agent could write an approval file directly; signing a click adds nothing until that stops.

## Non-goals

No change to the approval protocol, receipt formats or guard output (docket-vbl). No reverse direction. No work_mac changes. No security against root, a compromised owner session or the owner being fooled. No change to how builds look or report beyond which user runs them.

## Decisions

1. **Desktop: agents run as a separate Linux user (owner, docket-q-ec98b8fe7b530576 answer 1a).** A new system user `agent` runs Herdr (herdr-core serve, hold and every terminal), coordinators, builds, chats and their tools. The owner (`rpmessner`) keeps:
   - the docket window and its far service
   - the approval store and docket data under `~/.local/share/docket`, the pairing file and verification history
   - the GitHub token able to merge (gh keyring), and the owner's SSH keys
   - the graphical session, compositor and session bus

   The agent user gets: its own home with its own toolchains (rustup, cargo, mise, node), its own GitHub token that can push branches and open pull requests but has no merge right (branch protection on the integration branch enforces it), group write to the repo checkouts under a shared directory, and an hc socket the owner's window can read.

2. **What crosses the boundary.** Docket already treats Herdr as read-only from the window (`ticket=` labels, terminal state). The window reads the agent user's Herdr socket; agents send notices to the owner through `hc send` as today. Agents never write owner files: tickets and documents live in Git checkouts the agent group can write; owner records (approval receipts, Go marks written with `--owner`, pairing, install receipts) stay owner-only. `docket guard paths` already names the owner-only paths; on the desktop they become enforced by file ownership, not hooks.

3. **my_mac: Touch ID for each approval (owner, answer 2a).** The approving window on my_mac holds a Secure Enclave P-256 key created with a user-presence access control (`.userPresence` or `.biometryCurrentSet`). Each Approve on desktop asks for Touch ID; an agent can't satisfy it. my_mac stays one macOS user; no agent confinement there beyond what the key requires.

4. **Desktop verifier key: TPM 2.0.** The far service's key for challenges and receipt seals lives in the desktop's TPM (present: `/dev/tpmrm0`, TPM 2.0), sealed to the owner (not readable by `agent`), through a reviewed library; no key file.

5. **Order.** Desktop separation first, as its own epic, because it changes how every build runs. Then the TPM verifier key. Then the my_mac Touch ID signer, asked before each change on my_mac. Then the rule 1 deployment check flips to ready for that pair, then an owner trial in a disposable repo, then real use.

6. **Rule 1 deployment check.** `docket pull pair` and the card's Setup state stay fail-closed until a probe on each end proves, from a real agent session: the agent user can't read or write the approval store or pairing file, can't use the merge token, can't drive the owner's window (no input injection, no session bus, no ptrace), and the key is non-exportable and needs presence (my_mac) or is owner-sealed (desktop TPM). The probe's result is what turns signing on; nothing is asserted.

## Migration states (desktop)

| State | Agents run as | Owner records | Exit |
|---|---|---|---|
| Today | owner | writable by agents | start migration |
| Dual | owner and `agent` (new builds) | owner-only, read by window | all live sessions moved |
| Separated | `agent` only | owner-only | rule 1 probe passes |
| Rolled back | owner | owner-only kept | owner decides |

Rules: a running build is never moved mid-run; new builds start as `agent` once the toolchain and checkouts are ready. Rollback leaves the stricter file ownership in place.

## Acceptance checks

- From an `agent` shell: writing `~/.local/share/docket` receipts, the pairing file or a Go mark as owner fails; `gh pr merge` fails for lack of permission; reading the TPM key fails; `ydotool`, `hyprctl dispatch` and the session bus are refused.
- From the owner: the window shows builds, questions and terminals as today; approving locally still works; merges still work.
- Every repo's gate still passes when run by `agent`.
- On my_mac: Approve on desktop prompts Touch ID; cancelling it sends nothing; an agent-driven click without a finger fails.
- Owner trial per signed-far-approval.md.

## Verification plan

Probes first, on disposable fixtures: a scratch `agent` user and a scratch repo on the desktop, before any real build moves. Rule 1 probe as a script both machines run, read by docket's deployment check. verify-merge after the receipt writers change hands.

## Ask-first boundaries

Creating the `agent` user, changing branch protection, moving Herdr, any change on my_mac, revoking or creating GitHub tokens, and any change to dotfiles or skills.

## Left to the builder

Exact group and directory layout for shared checkouts, how hc reaches the agent user's Herdr socket, TPM and Secure Enclave bindings, and probe mechanics.
