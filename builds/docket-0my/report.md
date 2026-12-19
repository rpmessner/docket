# docket-0my report: records-only merges (docket side)

Branch `feat/docket-0my-records-merge`, passing HEAD `da87cfddcf2bbf855b10f6c1fa32f28d8335005a`. That HEAD merges integration tip `5cf1ebd3`. Not pushed. Ticket status is unchanged. I started no terminals or windows.

Commits (no merges): `3a706654` feature, `a4121fed` verify-merge cases and docs, `3e655a71` advisory parse only when on, `5d91030c` test split. Merges from integration: `40b00d87` (a68ab306) and `da87cfdd` (5cf1ebd3).

## What changed

- **Setting.** `records_merge = true` (boolean, off by default) is read only from cached `origin/<default>:docket.toml`. That is the same blob as `work_branch`, never the working tree (`Repository::branches` → `Branches.records_merge`, serde-skipped, so `docket branch --json` is unchanged). `advisory_checks` for the records rule comes from that same blob, and only when the setting is on. A non-boolean setting, or an advisory list that is not a list while the setting is on, makes the work branch unresolved (fail closed). Linked projects ignore the setting, because their pulls live in the code repo, and so do projects whose work branch is the default branch (`Rules::WorkBranch { records }`, `Rules::records_merge()`).
- **Verdict.** New `Verdict::RecordsOnly` → JSON `"reason":"records_only"`, `approved:true`, `approved_at:null`, exit 0, same six keys. Text output: `URL: Allowed without owner approval for HEAD: records only: every change is under tickets/ and required checks pass`.
- **Rule** (`Store::merge_verdict` → `Store::allows_records`, in core):
  - The owner path runs first.
  - Only `missing`, `stale` or `unrecorded` give way. Corrupt or foreign receipts (`not_owner`, `malformed`, …) keep refusing.
  - The target must be the resolved work branch.
  - Then the file list (read lazily) must be complete. Otherwise the verdict is `unavailable` (exit 1).
  - The list must be non-empty, and every path, including both sides of a rename, must be under `tickets/` with no empty, `.` or `..` component. Otherwise the owner refusal stands unchanged.
  - Then the required checks (all but advisory, matched by name or context as in the window) decide: `records_only`, or `checks_failed`, `checks_pending` or `checks_missing`.
- **File list** (`pull/records.rs`, `forge::pull_files_command`, CLI `read_files`):
  - Fetched with `gh api repos/O/R/pulls/N/files?per_page=100&page=K --jq '[.[]|{filename,previous_filename}]'`, one page per call, pages `1..ceil(changedFiles/100)`.
  - Every page but the last must be full and the last must hold the remainder. `changedFiles` must be present and ≤ 3000.
  - Any failed page, malformed page or count mismatch makes the list unreadable.
- **Field list.** `changedFiles,statusCheckRollup` are requested only when the setting is on. Every other project sends the same `gh` field list as before.
- **Docs.** `docs/specs/docket.md` decision 13 (docket-0my paragraph), the `docs/specs/pull-approval.md` contract (second allow, ABA note) and a README paragraph under the work-branch section.

## Evidence

- `crates/docket-core/tests/records_merge.rs` is an exhaustive model of the real `Store::merge_verdict`.
  - It covers 6,048 combinations of (open / off / on / registered+on / on only in working tree / linked+on / unresolved) × recording × target × receipt × file list (tickets, rename inside, rename from code, mixed, empty, unreadable) × checks (passed, advisory failed, required failed, pending, none, only advisory).
  - Result: 48 `records_only`, 396 `owner_approved`, 0 mismatches. It also asserts the file list is fetched only when the rule applies.
  - Controls, as the coordinator asked: setting on only in the working tree changes nothing; a working-tree advisory list doesn't exempt a check; a malformed advisory list matters only with the setting on; a non-boolean setting leaves the work branch unresolved.
- CLI `crates/docket-cli/tests/receipt.rs` (fake `gh`):
  - `records_only_pull_merges_into_the_work_branch_without_approve` covers 250 files over 3 pages with an advisory failure (allowed), another path, a rename out of code, another branch, checks failed/pending/only-advisory/none, a missing page, a short page and 3001 files.
  - `records_merge_is_off_unless_committed_on_the_default_branch` uses the old field list and an on-only-in-working-tree setting.
- **Live GitHub probe.** The real endpoint for rpmessner/docket PR 381 (`changedFiles` 1020) returned 11 pages (10×100 + 20) with exactly the keys `filename`, `previous_filename`. The jq output parses into the strict struct.
- **verify-merge** (unittest OK; full run exit 0 against the installed guards at dotfiles `62fea81` and skills `2369424`):
  ```
  linked model: 10080 states (386 approve), 0 mismatches
  records model: 6048 states (48 records only, 396 owner), 0 mismatches
  docket: 64 receipt cases, 0 mismatches
  Python/shell/Pi: switched
  Python/shell/Pi records merge: not enabled
  racing push … refused; linked transitions … verified; work branch transitions … refused
  441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies
  ```
  - New receipt cases: `records-allowed`, `-advisory-failed`, `-rename` (allowed); `-other-path`, `-rename-out`, `-other-branch`, `-setting-off`, `-local-only` (`unrecorded`); `-checks-failed`/`-pending`/`-missing`; `-unreadable` (`unavailable`, exit 1); `-not-owner` (`not_owner`, exit 1). There are also wrong-pin and `--auto` commands on `records-allowed`.
  - Guard results for records cases are classified separately. A guard is either `not enabled` (refuses all of them) or `enabled` (exactly the allowed ones). Anything else is a mismatch.
  - Against the **proposed** hooks (below) the same run exits 0 with `Python/shell/Pi records merge: enabled`.
- **Weakenings**, each applied alone and reverted, run on the model or unit tests and on a scratch copy of verify-merge that skips the model and receipt tests:

  | Weakening | Model / unit failure | Receipt-case failure |
  | --- | --- | --- |
  | setting: accept any blob | model `(WorkOff, …)` and working-tree control | `work-unrecorded` (first case to trip) |
  | target: drop the `branch != base` check | model | `records-other-branch` |
  | paths: `any` instead of `all` | `records` unit test | `records-other-path` |
  | rename: ignore `previous_filename` | unit test | `records-rename-out` |
  | checks: `Failed` → Ok | model | `records-checks-failed` |
  | full list: `break` on a failed page | unit test | `records-unreadable` |
  | gate: `NotOwner` gives way | model | `records-not-owner` |

  All edits were reverted; the tree was clean afterwards. The new SKILL.md lists all seven.
- **Final gate.** `flock … closeout.py gate docket-0my --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate docket-0my: ok`, `gates feat/docket-0my-records-merge: ok`. The first attempt failed on `too_many_lines` in the new test; I split the test and reran.
- **Recorded gates** at `da87cfdd`, from ~/dev/utils/docket: `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-0my --gate-timeout 3000` with these gates in order, all ok:
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
  2. `python3 -B -m unittest discover -s .agents/skills/verify-merge`
  3. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- sh -c "PATH=$HOME/.local/share/mise/installs/shfmt/3.14.1:$PATH python3 .agents/skills/verify-merge/verify-merge.py $HOME/dev/dotfiles/agents/claude-hooks $HOME/dev/utils/skills/pi/house-guard/index.ts"`

  The shfmt path is needed because the mise shim doesn't resolve outside the dotfiles tree.

## Guard proposals (not applied; for the coordinators to file)

### dotfiles `agents/claude-hooks` (base `62fea81`)

`test_merge_approval` passes: 32 tests with the patch, 31 without it. The new test fails against the unpatched `merge-approval.py`. Tests need a real shfmt on PATH (`PATH=~/.local/share/mise/installs/shfmt/3.14.1:$PATH`) when run outside the dotfiles tree.

```diff
--- a/agents/claude-hooks/merge-approval.py
+++ b/agents/claude-hooks/merge-approval.py
@@ -79,7 +79,11 @@ def require_approval(url, cwd, pin):
             or not valid_approved_at(record.get('approved_at'))
             or type(record['version']) is not int or record['version'] != 1 or record['pull'] != url):
         refuse(f'Unexpected approval response for {url}. Check the installed docket version and PR URL.')
-    if record['approved'] is not True or record['reason'] != 'owner_approved':
+    # docket-0my: records_only allows a pull changing only tickets/ into the work branch of a
+    # project with records_merge on, once its required checks pass. No owner time applies.
+    if record['reason'] == 'records_only' and record.get('approved_at') is not None:
+        refuse(f'Unexpected approval response for {url}. Check the installed docket version and PR URL.')
+    if record['approved'] is not True or record['reason'] not in ('owner_approved', 'records_only'):
         refuse(f'No approval on record for {url}. Wait for owner approval of the current head.')
     if record['head'] != pin:
         refuse(f'Wrong head pin for {url}. Check the current head and retry with a fresh pin.')
--- a/agents/claude-hooks/test_merge_approval.py
+++ b/agents/claude-hooks/test_merge_approval.py
@@ -162,6 +162,20 @@
         self.output.write_text(json.dumps(dict(signed, head=MOVED)))
         self.check(f'{MERGE} {PIN}', 2, 'Wrong head pin')
 
+    def test_records_only_verdict(self):
+        # docket-0my: docket allows a tickets-only pull into the work branch without Approve.
+        records = dict(APPROVED, reason='records_only', approved_at=None)
+        for record in (records, {k: v for k, v in records.items() if k != 'approved_at'}):
+            with self.subTest(record=record):
+                self.output.write_text(json.dumps(record))
+                self.check(f'{MERGE} {PIN}', 0)
+                self.check(f'{MERGE} --match-head-commit {MOVED}', 2, 'Wrong head pin')
+                self.check(f'{MERGE} {PIN} --auto', 2, 'Remove --auto')
+        for change in (dict(approved=False), dict(head=MOVED), dict(approved_at='2026-12-17T14:32:00Z')):
+            with self.subTest(change=change):
+                self.output.write_text(json.dumps(dict(records, **change)))
+                self.check(f'{MERGE} {PIN}', 2, URL)
+
     def test_invalid_approved_at(self):
--- a/agents/README.md
+++ b/agents/README.md
@@ -23,6 +23,8 @@
 with `approved: true` and `reason: owner_approved`. A changed or unrecorded head needs fresh approval.
+It also accepts `reason: records_only` with `approved_at: null`: docket allows a pull request changing only
+`tickets/` into the work branch of a project with `records_merge = true`, once its required checks pass.
```

The `refuse()` footer ("Only the owner can approve this PR…") stays: it shows only on refusals, and it is still true for everything that isn't a records pull.

### skills `pi/house-guard` (base `2369424`)

`index.ts` needs no change: it delegates to the shell hook. There is one test addition. `node pi/house-guard/test.ts` with `HOUSE_GUARD_HOOKS_DIR` pointing at the patched hooks prints `all ok` (419 ok). With the current hooks it fails at the first records `allow`.

```diff
--- a/pi/house-guard/test.ts
+++ b/pi/house-guard/test.ts
@@ -589,6 +589,20 @@
 for (const cmd of spellings) expect("block", cmd, repo, absent);
 record(approved);
 for (const cmd of spellings) expect("allow", cmd, repo);
+// docket-0my: a records-only verdict allows the same pinned merge; it carries no owner time.
+const recordsOnly = { ...approved, approved_at: null, reason: "records_only" };
+record(recordsOnly);
+for (const cmd of spellings) expect("allow", cmd, repo);
+expect("block", merge.replace(head, moved), repo, `Wrong head pin for ${url}`);
+expect("block", `${merge} --auto`, repo, "Remove --auto");
+for (const [changes, reason] of [
+	[{ approved: false }, absent], [{ head: moved }, `Wrong head pin for ${url}`],
+	[{ approved_at: "2026-12-17T14:32:00Z" }, unexpected], [{ reason: "records" }, absent],
+] as const) {
+	record({ ...recordsOnly, ...changes });
+	expect("block", merge, repo, reason);
+}
+record(approved);
 expect("allow", `cd ${repo} && gh pr merge 42 ${pin}`);
```

**Rollout.** Install docket first. Old guards keep refusing `records_only` (verified: "records merge: not enabled"). Then install both guard patches together and rerun verify-merge, expecting `records merge: enabled` on all three paths. Turn `records_merge = true` on per project through a pull request to its default branch; that pull request needs the owner's Approve, because it changes `docket.toml`. The house rule text in `~/dev/AGENTS.md` ("Merge only after I select Approve") needs an exception line once this is on. That edit belongs to the owner and coordinator.

## Review (code-review, run in this session against a54f77f3)

**Standards.**
- Fixed: arithmetic, `.ok()` and `Cell` lint violations, `expect` outside cfg(test), and a test over 100 lines.
- Fixed (Important): `advisory_checks` from the cached blob was originally parsed strictly whatever the setting. That could have turned an unrelated malformed key into `work_branch_unresolved` for projects without the setting. It is now parsed only when `records_merge` is on.
- No `#[allow]`; I added no expectations. I kept the records rule as its own function instead of folding it into the linked Rule 5 path (divergent cases stay separate).

**Spec** (ticket and brief decisions):
- Off by default, per project, a single boolean: ✓.
- Full paginated list; refuse when it is truncated or unreadable: ✓.
- Renames count both sides: ✓.
- Only the resolved work branch counts; Open and Unresolved refuse: ✓.
- Failing, pending or missing required checks refuse: ✓, with "required" = not advisory per the coordinator's answer.
- Distinct reason, and old guards keep refusing: ✓ (verify-merge "not enabled").
- verify-merge covers allowed, other path, other branch, checks failing, setting off and unreadable list, with a weakening per rule: ✓.
- The coordinator's extra asks, both done: the advisory-failing-allowed / non-advisory-failing-refused case (`records-advisory-failed` / `records-checks-failed`), and the working-tree-setting-does-nothing test (`records-local-only` plus core and CLI tests).

**Risk.**
- Wire format: one new reason value. Same key set; `approved_at` is null. `docket branch --json` is unchanged.
- Public API: `Rules::WorkBranch` gains `records` (workspace-internal), `CheckRollup` gains `name`/`context`, and `Verdict` gains a variant. The far-listing match was updated.
- Shared config: one new `docket.toml` key, read only from cached origin.
- Concurrency, open:
  - (a) The REST file list carries no head. A push that moves the head away and back while the list is read is not detected; any other push fails the pinned merge, since `changedFiles` is bound to the viewed head. This is documented in the contract.
  - (b) Base retargets racing between `pull show` and the merge remain outside GitHub's atomic pin, as for existing rules.
- Timing, open: each page is one `gh` call of about 0.5s. The Python guard gives `docket pull show` 5s, so records pull requests over roughly 6–7 pages (600+ files) may time out. That fails closed: the merge is refused and needs Approve. I deliberately did not propose raising the timeout, because the Claude hook budget is 15s and a hook timeout must not become fail-open.

**Unverified.**
- No real open records PR was run end to end against live GitHub. The only open candidates are merged, so `pull show` returns `closed`. The listing endpoint and page shape were verified live.
- The window still shows records pulls as needing Approve. That is outside scope (Design: none).

## Remaining work and discovered work

- Coordinators file and land the two guard proposals above.
- An owner/AGENTS.md house-rule exception for records merges once the guards land.
- Possible follow-up: show `records_only` on the window's pull card. Not built, because it is user-visible.

## Final gate output

```
check_gate docket-0my: ok
gates feat/docket-0my-records-merge: ok
```

---

# Round 2: `builds/` counts as records (owner answer docket-q-1accdba2dd1b728a, "A: tickets/ and builds/")

Passing HEAD is `9a7b9d52752f44356200dba604631645b3162f92`, which merges integration tip `63717604`. Not pushed, and ticket status is unchanged.

Round-2 commits:
- `cbfea9bf`: builds/ counts as records.
- `1eed7e10`: build fixes after the merge. The `Rules::WorkBranch` pattern in `recorded.rs` needed `..`, and the three `capacity.rs` `BTreeMap` paths that clippy flagged are now unqualified.
- Merges: `71c376d5` (8d8483a8), `4fc21111` (d84186e2), `a56512e7` (41e73bb4), `52cc6f3b` (0f10ad63), `f7fdb67f` (775bfab0), `2c03228e` (5773459f), `9a7b9d52` (63717604).
- Conflicts:
  - verify-merge `SKILL.md` / `verify-merge.py`: kept both sides.
  - `tickets/docket-0my.md`: took integration's `stage: "merge-approval"`.
- I aborted the earlier 550e856a merge as instructed and never committed it.

## What changed
- `pull/records.rs`: a records path is one inside `tickets/` or `builds/`, with no empty, `.` or `..` component. A list may mix the two trees. Any other path, including the old side of a rename, means the change is not records-only.
- The text verdict now reads "records only: every change is under tickets/ or builds/ and required checks pass".
- Doc comments, the README, `docs/specs/docket.md` decision 13 (citing the owner decision), `pull-approval.md` and the verify-merge `SKILL.md` now say `tickets/` or `builds/`.

## Tests added
- **Unit:** `builds/x` qualifies and `builds`, `builds/`, `Builds/a.md`, `buildsx/a.md`, `builds/../src/main.rs` and `docs/builds/a.md` do not. A `builds/`-only list qualifies, a mixed `tickets/` + `builds/` list (with a rename inside `builds/`) qualifies, and adding `src/main.rs` disqualifies it. A rename from `docs/` into `builds/` also disqualifies.
- **Model** (`records_merge.rs`): three new file kinds, `Builds`, `TicketsAndBuilds` and `BuildsPlusOther`. The model now covers 9,072 states: 96 `records_only`, 594 `owner_approved`, 0 mismatches.
- **CLI** (`receipt.rs`): a `builds/`-only change is `records_only`; 250 ticket files plus `builds/` files is `records_only`; the same plus `src/main.rs` is `unrecorded`.
- **verify-merge:** `records-builds` and `records-tickets-builds` are allowed; `records-builds-plus-other` is refused (`unrecorded`). The receipt case count is now 68. The expected model summary is updated to (9072, 96, 594).

## Evidence
- The final gate passed at 9a7b9d52, run without the outer flock as you instructed (`check_gate docket-0my: ok`, `gates feat/docket-0my-records-merge: ok`). The run was `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-0my --gate-timeout 3400`, from the main checkout, with these gates in order:
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
  2. `python3 -B -m unittest discover -s .agents/skills/verify-merge`
  3. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- sh -c "PATH=$HOME/.local/share/mise/installs/shfmt/3.14.1:$PATH python3 .agents/skills/verify-merge/verify-merge.py $HOME/dev/dotfiles/agents/claude-hooks $HOME/dev/utils/skills/pi/house-guard/index.ts"`
- The **installed** guards now include dotfiles `513bec4` (dot-27u, accepts `records_only`). Direct verify-merge output at 2c03228e (the run before the last tip):
  ```
  records model: 9072 states (96 records only, 594 owner), 0 mismatches
  docket: 68 receipt cases, 0 mismatches
  Python/shell/Pi: switched
  Python/shell/Pi records merge: enabled
  441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies
  ```
  That means the landed guards allow exactly the records cases, including the new `builds/` ones, and refuse `records-builds-plus-other`. They need no change for `builds/`, because the path rule lives only in docket.
- **Refusal seen once:** at 2c03228e, the skills closeout refused with `refused at check_gate docket-0my: expected default branch main`, because the main checkout is on `feat/docket-dnc.37.3-split-desk`. I changed nothing for it. Run directly at the same head, `scripts/gate.sh` and verify-merge both passed. At 9a7b9d52 the same closeout command passed.

## Review (this round)
- **Standards:** one constant list `RECORDS`; I added no new abstractions. Clippy and fmt are clean in the gate.
- **Spec:** `builds/` alone and mixed changes qualify, and one outside file disqualifies, as asked. Everything else is unchanged.
- **Risk:** this widens what the owner opted into. `builds/` holds build documents, not code. Any path outside the two trees still disqualifies, and so does a rename out of code.
- **Weakenings:** the paths weakening (`any` instead of `all`) still applies to the shared `only_records`. The new `records-builds-plus-other` and model `BuildsPlusOther` cases also catch it. I did not rerun the seven weakenings this round, because the change touches only `is_record`'s tree list.

## Re-gate at the new head (coordinator request)
Head `9a7b9d52752f44356200dba604631645b3162f92`.

Merge note: this head already merges tip `63717604` (#409–#413), through merge commit `9a7b9d52`, so `git merge FETCH_HEAD` reported "Already up to date" and made no new commit.

I reran the three recorded gates through `closeout.py gate docket-0my` at this head: gate.sh, the verify-merge unittest and the full verify-merge. The result was `check_gate docket-0my: ok`, `gates feat/docket-0my-records-merge: ok`. Not pushed.
