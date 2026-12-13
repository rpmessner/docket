# Should Docket verify owner answers and Go marks?

For [docket-xw3](../tickets/docket-xw3.md), I recommend blocking accidental owner actions in Claude and pi first. Keep your CLI and window. You would have no extra steps, but **the record would still be an assertion**. If a reader must reject a fabricated approval even when the agent ignores its rules, choose isolated signing and verification instead.

The distinction matters for the planned lint hook. Its ticket rules out authority from an agent-editable file. A guard against mistakes alone cannot meet that requirement.

## What readers trust today

Sources below refer to Docket `82e57b6`, dotfiles `db9faef` and skills `7592fbb`. The threat model comes from the docket-xw3 brief. Your agents share your Linux account, files and shell. The likely mistake is following a bad instruction or copying an owner command. A determined process has the same ordinary file permissions as you. An owner-only file mode cannot distinguish you two. See [Linux path_resolution(7), Permissions](https://www.man7.org/linux/man-pages/man7/path_resolution.7.html).

- **Policy.** [The spec](../docs/specs/docket.md#L170) lets agents ask, add evidence or withdraw. Only the owner answers or reopens. `docket --skill` forbids agents to pass `--owner` and reserves window owner tests for scratch repos. The shared `~/dev/AGENTS.md`, under Workflow, requires your approval of that PR and forbids build pushes. It does not itself mention `--owner`.
- **Answers.** In `crates/docket-cli/src/`, `question/answer.rs` and `question/reopen.rs` turn the flag into `Role::Owner`. `args.rs` also recognizes deprecated `--ryan`. In `crates/docket-core/src/question/`, `store.rs` uses the main checkout's `questions/` and asserts owner for window decisions. `record.rs` checks the role on change. History stores action and time, not an authenticated answerer. Validation replays with the owner role and checks the resulting status, answer, time and evidence. A consistent invented history passes the same checks.
- **Go.** CLI `write.rs` passes the asserted role to `edit_go`. Core `ticket.rs` checks the role and refuses grants on closed tickets. `repository/store.rs` reads `{by: "owner", at: …}` under `<git common dir>/docket/go/<ticket-id>`. Clearing deletes the file. Worktrees share marks, clones do not. Legacy ticket marks still count unless superseded or consumed. `repository.rs::go_source` lets an epic approve descendants. Clearing a child's direct mark cannot revoke inherited approval. See [decisions 31–33](../docs/specs/docket.md#L258). Neither the timestamp nor `owner_name` proves identity.
- **Window.** `crates/docket-window/src/control.rs` routes `ui send answer`, `go` and `ungo` to window actions. `drawer.rs` and `graph/batch.rs` assert owner for marks. A current card check in core `question/store.rs` protects against answering a changed question, not against automation.
- **Merge.** Dotfiles `agents/README.md`, `agents/claude-hooks/block-dangerous-shell.sh` and `merge-approval.py::require_approval` describe an opt-in check on literal `gh pr merge`. When enabled, it reads `docket question ls --json` and requires a current answered confirm with `answer: "accept"` and the exact PR URL in evidence. No free text or old answer counts. It checks neither signer nor head commit. Approval can outlive a push. The hook does not mediate every way to merge.
- **Lint changes.** Dotfiles `tickets/dot-v8o.md`, read from the working tree on 2026-12-13 and not in `db9faef`, is an open proposal, not an installed check in this snapshot. It calls for comparing the staged tree against HEAD without executing repo code. An answered confirm must name the protected change. How to bind it is still open. Even a perfect diff match cannot identify the person who accepted it.

## What each choice buys

### Keep the rule, or enforce it at the agent tools

The rule alone costs nothing and stops neither a mistaken command nor a determined writer. A shared guard adds no step to your own shell or window. It can stop a literal command before it runs. It can also block harmless documentation examples and legitimate scratch tests.

Put the shell rule in dotfiles `agents/claude-hooks/block-dangerous-shell.sh`. Skills `pi/house-guard/index.ts` already calls that hook, but only for `bash`. Add Claude PreToolUse checks for file edits and writes and extend pi's `tool_call` handler to send equivalent paths to the same policy. A command filter cannot reliably see inside arbitrary programs. An unguarded tool, a replaced hook or a direct store change outside the harness still counts. This is mistake prevention under a shared account, not proof.

### Make the window the only owner interface

Remove CLI answer, reopen and mark writes, including legacy spellings. Remove the matching remote window actions too, or the shell still has an owner interface. Review batch, undo, migration and cleanup paths against decisions 31–33. You would need the window for every decision, including when working remotely. Normal clicks cost nothing extra.

This removes the copy-and-paste mistake at the cost of CLI use and some window tests. It does not protect the files. A same-account process can imitate the writer without driving the desktop. I would not trade away the CLI for that.

### Ask again when an approval is used

Have the merge or lint hook show a desktop question with the repo and actual PR head or staged change, never a terminal prompt. Default to cancel. Refuse on timeout, no desktop, or changed input. Bind execution to what you showed. The installed `zenity --help-question` lists `--question`, `--no-markup` and `--default-cancel`. Those are dialog controls, not a trusted channel.

You pay another click per protected operation and must be present when the agent acts. A mistaken accept alone would no longer suffice there. Dispatch would need a separate check, potentially once per child. A same-user process could skip or replace the local prompt. Later readers get no proof of the click.

### Sign each owner decision and verify before acting

The important question is who can **use** the key, even if nobody can copy it.

| Signer | Cost to you | What survives the shared account? |
| --- | --- | --- |
| Desktop keyring unlocked at login | Set up once, potentially no further prompts | [Secret Service §8](https://specifications.freedesktop.org/secret-service/latest/unlocking.html) permits other clients to access unlocked items. Without proven client isolation, even the mistaken CLI call could get signed. Do not assume this desktop isolates clients. |
| Separate OS account for the signer | Maintain a second account and a trusted approval session. Review each request there. | [Linux file permissions](https://www.man7.org/linux/man-pages/man7/path_resolution.7.html) can exclude the agent account. Keep the key and signer code there. An unrestricted signing service would give the privilege straight back. |
| Hardware-backed FIDO key | Enrol a key and backup. Touch for each signature, optionally verify with a PIN. | [OpenSSH ssh-keygen(1), FIDO authenticator](https://man.openbsd.org/ssh-keygen#FIDO_AUTHENTICATOR) describes a non-exportable device secret and distinct presence and verification requirements. Require presence in verification. An unattended command cannot supply a touch. A touch alone identifies neither the person nor what they thought they approved. Show the exact request on a trusted display. |

For either isolated option, I would require the following before calling an action verified:

1. Sign a versioned, unambiguous message with a stable repo identity, action, subject ID and prior revision. Include the exact question, options, evidence and response. For merge, bind the URL and head SHA. For lint, bind the base and digest of the precise protected staged change. Recompute at use and refuse if changed.
2. For Go, sign grant and clear, including ticket scope. Decide explicitly whether future epic children count. Otherwise sign a fixed list and require fresh approval for additions. Keep live steering local per decision 33. A protected latest revision outside agent control must survive deletion and reject replay of an old grant after clear or an old accept after reopen. A signature on a file alone cannot tell a reader that a newer file is missing.
3. Pin allowed keys and protect the verifier and latest revisions outside agent write access. Require verification in question readers, merge and lint checks, and Go selection before dispatch. Show unsigned history as unverified and require fresh approval for protected use. Plan key replacement and revocation. If agents can also perform the final operation directly, move that authority behind the verifier. Otherwise only an independent reader can detect a forgery, not prevent the operation.

## First slice if you choose mistake prevention

Start with one shared refusal policy and fixture tests in dotfiles and skills. Reject agent commands with either owner flag and owner `ui send` actions. Block recognizable direct shell writes and file-tool edits to main-checkout questions and the shared `docket/` steering store. Include legacy Go fields in ticket edits without banning normal ticket work. Resolve linked worktrees to their actual stores. Keep legitimate `question new`, evidence, withdrawal and read commands available.

Test both harness entry points against disposable main and linked checkouts. Check refusals leave both stores unchanged, ordinary work passes, and the owner's shell still works. Keep any scratch-only exception outside agent control. Document misses and false positives. Do not label existing approvals verified or count this slice as satisfying dot-v8o's stronger rule.
