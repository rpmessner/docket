# docket-fq7 — approval tied to the displayed head

Docket implementation ready for coordination, **not safe to rely on the installed guards yet**. Both still allow stale approvals. No external repo edits, real merge commands, real question writes, pushes or PRs. No scratch terminals or desktop windows started. Ticket left in progress for coordinator close-out; the pre-existing untracked ticket in the build checkout is untouched.

Branch `fix/docket-fq7-approval-tied-to-head`, commits `eb50c2b` (implementation and verification), `17f9581` (spec and routine), `ed418bd` (notice deduplication and replay). Integration merges `a8eba30`, `7e0e69e38b77e5facda2f08292c6236eb6ea5961` (final HEAD, includes `a2617f6`). No conflicts.

## Rule and records

An answered `confirm` must have `answer: "accept"`, the exact URL in evidence, and the **last** history entry must be an accept for the current full head. Any different commit fails, including a clean base update. Missing head counts only for an already merged PR, never for permission to merge. Reopening clears the live answer; generic answers never inherit a head. No historical record rewritten. The final history bullet is also the last object in `question ls --json` history; the head isn't on the header. Relevant JSON excerpt:

```json
{"kind":"confirm","status":"answered","answer":"accept","evidence":["https://github.com/demo/alpha/pull/7"],"history":[{"at":"2026-12-14T20:00:00Z","action":"accept","head":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]}
```

`head` is optional, 40 lowercase hex when present. Old docket at `b7c4fcc` uses `deny_unknown_fields` on Entry: decoding a new head-bearing history entry fails, so old question show/list and consumers needing that list can fail for the checkout. Upgrade readers before writers. A new watch receipt adds top-level `head` to the existing approval JSON under `pulls/<owner>/<repo>/<number>/<head>.json`; old readers only see `<number>.json` (possibly stale) or no receipt. Old watch files still read. Watch display prefers the exact head; `pull show` is local receipt history, not live authorization. Never feed watch receipts to the question guard.

## Verification

- Test-first table: missing field/signature failed before implementation. Same, moved, merged/headless, open/headless, wrong URL and reopen/reaccept tested through replay. Rendered refresh → stale → reapprove at both widths; watched refresh, fallback, old and new files, no checkout writes. Desktop alert after approval invalidation, no repeat on refresh. Remote listing checks the displayed oid too.
- External comparison, temporary HOME and stub gh only: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts` **exit 1 as expected**. `441 file sets (3 approve, 202 invalid), 136 command checks (0 conservative denials); 12 discrepancies`. All expected=False python=True wrapper=True pi=True: `moved-head`, `legacy`, `cli`, `confirm-12-{1,3,5,pull}`, `confirm-4-{1,3,4,5,pull}`. One moved, eleven headless. Nothing else. Log `/tmp/fq7-verify-final.log`. Verifier Python unit tests: 2 passed. No live GitHub check or destructive mutation probe.
- First gate exposed an obsolete test fixture using generic Accept as live approval. Replaced it with displayed-head acceptance, retained local-reopen suppression, added a fresh notification test. Four focused alert tests passed. Final merged gate `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` **exit 0**, full output `/tmp/fq7-gate-merged.log`. Window 307 passed, 0 failed. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (513 tests, 0 expectations)
Ran 10 tests in 0.339s
OK
```

Main checkout `docket check`: valid, no errors, unrelated claimed/nothing-running warnings for docket-4bo.11 and docket-s1m. `git diff --check` clean.

## Review against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4

- Standards: kept the existing decision machine and derived stale status, no changed action rules or lint exceptions. Fixed over-budget functions in pulls/view.rs and input_tests/wake.rs and disallowed Result conversion. No remaining important issues.
- Spec: fixed notice keys in pulls.rs to count once per invalidated approval, not each later push. Compare uses immutable old...new GitHub ahead_by; a failed lookup never guesses or blocks the decision. Legacy shows previous commit unknown. Watched and question-backed receipts are separate. Failing/conflicting pulls still use Send back. No missing Docket criteria identified.
- Risk: record.rs checks the live acceptance against current evidence so evidence added after reopening doesn't invalidate history. Store locks and exact displayed-card checks retained; watch publish is no-clobber per head. Rust callers must supply a head and merged status. Old-reader break and **critical external guard rollout** remain as above. No independent review of unrelated integration changes, live network or live owner data.

## Proposed dotfiles patch (text only)

`agents/claude-hooks/merge-approval.py`: keep checkout resolution, switch, literal argv checks, and existing error handling. Fetch from the canonical URL at decision time; timeout, missing tool, unknown state, invalid JSON, malformed oid, mismatch or failed list must refuse. Also require a literal matching `--match-head-commit` so GitHub rejects a push racing the check. Don't permit deferred auto-merge. Proposed hunks (direct `require_approval(url,cwd)` remains the file-oracle API; only the command checker requires a pin):

```diff
-def require_approval(url, cwd):
+def require_approval(url, cwd, pin=None):
     try:
+        pr = read_json(cwd, 'gh', 'pr', 'view', url, '--json', 'headRefOid,state')
+        head = pr.get('headRefOid') if isinstance(pr, dict) else None
+        if (not isinstance(head, str) or not re.fullmatch('[0-9a-f]{40}', head)
+                or pr.get('state') != 'OPEN' or (pin is not None and pin != head)):
+            raise ValueError('Cannot confirm open pull at approved head.')
         questions = read_json(cwd, 'docket', 'question', 'ls', '--json')
@@
         for q in questions:
+            history = q.get('history')
+            last = history[-1] if isinstance(history, list) and history else None
             if (q.get('kind') == 'confirm' and q.get('status') == 'answered'
                     and q.get('answer') == 'accept' and isinstance(q.get('evidence'), list)
-                    and url in q['evidence']):
+                    and url in q['evidence'] and isinstance(last, dict)
+                    and last.get('action') == 'accept' and last.get('head') == head):
                 return
@@
 def target(args, cwd):
+    pin = None
@@
-        elif flag in ('-A', '--author-email', '-b', '--body', '-F', '--body-file',
-                      '--match-head-commit', '-t', '--subject'):
+        elif flag == '--match-head-commit':
+            if pin is not None:
+                raise ValueError('Duplicate head pin.')
+            pin = value if equals else next(words, '')
+        elif flag == '--auto':
+            raise ValueError('Use immediate pinned merge.')
+        elif flag in ('-A', '--author-email', '-b', '--body', '-F', '--body-file',
+                      '-t', '--subject'):
@@
-    match = re.fullmatch(PR, selector or '')
+    if not re.fullmatch('[0-9a-f]{40}', pin or ''):
+        raise ValueError('Require --match-head-commit <approved-sha>.')
+    match = re.fullmatch(PR, selector or '')
@@
-        return selector, checkout(match[1])
+        return selector, checkout(match[1]), pin
@@
-        return f'{url}/pull/{selector}', cwd
-    return f'https://github.com/{repo}/pull/{selector}', checkout(repo)
+        return f'{url}/pull/{selector}', cwd, pin
+    return f'https://github.com/{repo}/pull/{selector}', checkout(repo), pin
```

Update RUN_ALONE to include the pin. `checker` already splats `target` into `require_approval`. The command corpus counts stricter unpinned denials separately; file controls use a valid pin. Add guard tests for missing/duplicate/wrong pins, timeout, closed state, malformed output and branch movement. Only use immediate merges where the server enforces the expected head, not unattended queues.

## Proposed skills patch (text only)

`pi/house-guard/index.ts` does **not** have an independent predicate. It calls the same `block-dangerous-shell.sh`. Deploy the patched hook to the actual hooks directory used by Pi, including any override. Don't duplicate the lookup. Harden the wrapper's refusal path so an empty stderr on status 2 cannot become a falsy allow, and keep timeout failure closed:

```diff
-        if (r.status === 2) return r.stderr.trim();
+        if (r.status === 2) return r.stderr.trim() || `BLOCKED: ${hook} refused the command.`;
```

In `test.ts` use a scratch hook and stub gh as in verify-merge. With the fixture above and a literal pin matching the stub's live head, assert `check` returns undefined for head `a` × 40, a nonempty refusal after the stub moves to `b` × 40 (even with updated pin), and refusal for missing recorded head or failed lookup. Rerun the comparison against both installed paths; require zero discrepancies before trusting merges. Until then stop merges on stale or unverified records. No patches applied outside Docket.

## Try it

Native GPUI only; no preview unit, owner URL, database, browser walkthrough or video. Open `/tmp/fq7-shots-final/watch-earlier-658.png` and `/tmp/fq7-shots-final/watch-earlier-1198.png` (inspected both). The made-up alpha #7 row shows “Approved at an earlier version · 3 new commits”, one waiting and Approve on Local. The test clicks again and verifies the new receipt and retained old one. Reproduce from this worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_WATCH_SHOTS="$shots" cargo test --locked -p docket-window approval_moves
printf '%s\n' "$shots"/*.png
```

No real approval needed. Coordinator owns publication and ticket close-out.
