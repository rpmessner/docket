# docket-hp7.3 — read a build loop as JSON

`docket doc show loop <ticket> --json` resolves the main checkout like `doc path`, reads one file in core and prints a typed JSON object. No changes to the launcher, skills, live sessions or file format. The contract is in `docs/loop-json.md`.

- Feature: `8159aa7e0e1357a71564d00dfc1f79c169b69085` on `feat/docket-hp7.3-loop-json`.
- Final HEAD: `dc3bbc089ae692e0e3c6d786e58167bd32c06c6a`, incorporating integration `7f8413e` as requested by t1fx. Clean worktree. No push or PR. No scratch terminals or windows.
- Remaining: coordinator verification and publication. Consumer changes belong in the skills repository, not this ticket.

## Format

`# Loop: <primary ticket>` followed by `- Key: value` bullets. Workers have Build name, Tickets, Worktree, Branch, Base SHA, Coordinator, Model, Brief, Report and Fix rounds. Author: coordinator replaces the worker fields for a self-build. Launch or Terminal marks `launched`, otherwise `prepared`; Round HEAD prefixes either with `round `. This is recorded state, not proof of liveness or parking. `round` is one-based, `fix_rounds` is the file count. Missing scalars are null and absent lists empty. Older Build/Base labels, comma-separated lists and annotated fix counts are supported.

The swarm header is `# Loop: swarm YYYY-MM-DD`. Its ticket comes from the directory; dated bullets become ordered `{date,text}` entries. There is no single worker. Nonblank lines without a known interpretation appear as `{line,text}` in `unknown`, with original text and one-based line numbers. The two narrative builds have null state. Missing or malformed files exit 2 with a diagnostic.

## Verification

- Red: new CLI test failed on the missing-file diagnostic before the command existed. Green: six parser tests, five CLI binary tests and nineteen document tests passed. The CLI test covers missing and malformed files, successful JSON, and unchanged input. The real hp7.3 loop returned terminal `t24s`, round 1, state `launched`.
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` after integration: exit 0. Format, Clippy and workspace tests passed. The missing evidence/recommendation warnings came from a test fixture. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (819 tests, 0 expectations)
Ran 10 tests in 0.255s
OK
```

Main checkout `docket check`: valid, no errors; unrelated warning `docket-4bo.13: claimed, nothing running`.

## Review against e8a700d4fa678c1c11b7b86f750b441e4fdb7342

- Standards: read-only projection, no transition engine, dependencies or guard changes. First `git -C /home/rpmessner/dev/utils/docket-loopjson commit -m 'Read build loops as JSON with docket doc show loop (docket-hp7.3)'` refused both `crates/docket-core/src/doc/fixtures/{round,swarm}.md`: `not a document layout path`, suggested `docket doc path <kind> docket-core`. Renamed test data to `.txt` with coordinator approval, retested and committed with hooks intact. No open standards findings.
- Spec: current builds, self-builds, historical formats, repeated notes, missing and malformed inputs covered. No guessed terminal from roster or narrative prose. No open requirements.
- Risk: the JSON contract distinguishes null from empty lists; ambiguous duplicate singleton keys are errors, not Python's last-match wins. The command does not lock the writer or guarantee stability across reads. Keep the launcher's existing locked recheck, file identity checks and fresh Herdr checks for mutations. No open Critical or Important findings. Live orchestration and changing the three scripts were outside review scope. Ready.

## Real-file sweep

Ran this worktree's `target/debug/docket doc show loop <directory-name> --json` from the main checkout for every `builds/*/loop.md`. All 127 returned JSON, 124 fully parsed (113 launched, 7 round launched, 4 prepared), 3 contained 133 unknown lines, 0 errors. Verified the 124 records' worktree, branch, report, brief, terminal, round and ordered design lines against the originals, including null terminals for prepared builds. All 361 dated entries matched the original dates and text in order. Inputs were unchanged across each read. This is a snapshot; launches continued during development.

Every unknown line follows. The swarm roster is intentionally not interpreted as one worker; the two narrative formats remain prose.

### docket-dnc.10 (4 lines)

```text
3: - Build: docket-drawer (same session, t3d), worktree ~/dev/utils/docket-drawer
4: - Branch: feat/docket-dnc.10-questions stacked on feat/docket-dnc.9-drawer (PR #32)
5: - Model: openai-codex/gpt-6.3-astra. Coordinator: t1
6: - Brief/report: builds/docket-dnc.10/{brief,report}.md
```

### docket-dnc.11 (116 lines)

```text
3: - dotfiles-docket t3p: docket-dnc.11 dotfiles half, ~/dev/dotfiles-docket, feat/docket-cutover
4: - skills-docket t3q: docket-dnc.11 skills half, ~/dev/utils/skills-docket, feat/docket-cutover
5: - dotfiles-mergerule t3r: docket-dnc.12, ~/dev/dotfiles-mergerule (feat/merge-approval-rule) and ~/dev/utils/skills-mergerule (test/merge-approval-rule)
6: - helpcheck t3s: docket-dnc.17 follow-up, scratch folder, no commits
7: - Briefs and reports: builds/<ticket>/evidence/<tag>-brief.md and <tag>-report.md
8: - Model: openai-codex/gpt-6.3-astra. Coordinator: t1
9: docket-helpfix t3v
10: docket-mutants t42
11: dotfiles-small t46 dot-k3h
12: dotfiles-theme t47 dot-5ua
13: dotfiles-nvimlock t48 dot-q7n
14: ofs-research t49 dot-dev
15: docket-triage t4c docket-dnc.24
16: docket-ages t4d
17: backlog-triage t4f
18: skills-qvy t4g
19: pstack-review t4h
20: skills-7on t4j
21: docket-answered t4k
22: docket-evidence t4n
23: docket-timeline t4q
24: docket-notice t4r
25: docket-badges t5j
26: skills-readme t5t
27: docket-go t5x
28: docket-prs t5y
29: form-engine coordinator t66
30: docket-stale t67
31: docket-choice t6b
32: docket-seam t6c
33: docket-notify t6d
34: docket-card t6f
35: docket-limit t6g
36: docket-wake t6h
37: docket-hum t6j
38: docket-owner t6k
39: docket-pullq t6p
40: docket-unread t6w
41: docket-forge t71
42: docket-nav t74
43: skills coordinator t75
44: docket-list t76
45: docket-formal t78
46: dotfiles-mergeguard t7c
47: docket-split t7d
48: docket-allgo t7f
49: docket-epics t7g
50: dotfiles-pushtests t7j
51: dotfiles-herdrcfg t7k
52: docket-split r2 t7t
53: docket-golog t7v
54: docket-gostore t7z
55: docket-stale t80
56: docket-divider t84
57: docket-triage t87
58: dotfiles-pgrole t8h
59: dotfiles-backup t8j
60: docket-route t8s
61: docket-gotab t8w
62: docket-gotab t8x
63: docket-gounk t8y
64: dotfiles-theme t91
65: dotfiles-blueprint t94
66: dotfiles-workport t104
67: dotfiles-coordres t105
68: dotfiles-runner t106
69: docket-backlog t127
70: dotfiles-linthook t12d
71: docket-wakeretry t12h
72: docket-ownerid t12j
73: dotfiles-ownerguard t12t
74: docket-history t12w
75: docket-pickup t12x
76: docket-mergehelp t12z
77: dotfiles-lintmsg t13c
78: docket-coordlink t13s
79: docket-select t13v
80: docket-answered2 t13y
81: docket-scope t13z
82: docket-steps t141
83: dotfiles-askhook t14j
84: docket-noprq t14q
85: docket-watch t14r
86: dotfiles-hookreg t14s
87: docket-quiet t152
88: docket-twotix t153
89: dotfiles-prune-inventory dot-6el.1 t15p
90: dotfiles-prune-wsl dot-6el.2 t15q
91: dotfiles-prune-nvim dot-6el.3 t15r
92: dotfiles-prune-omarchy dot-6el.4 t15s
93: dotfiles-prune-tmux dot-6el.5 t15t
94: dotfiles-prune-docs dot-6el.6 t15v
95: docket-holdkeep t15w
96: dotfiles-guarddest t168
97: dotfiles-tmuxtrim t169
98: dotfiles-winretire t16b
99: docket-steplinks t16c
100: dotfiles-links t16f
101: dotfiles-follow t16g
102: dotfiles-nvimpkg t16h
103: dotfiles-toolcfg t16j
104: dotfiles-docsfix t16k
105: dotfiles-roadmap t16m
106: dotfiles-nvimcut t16n
107: dotfiles-langpacks t16p
108: dotfiles-leftovers t16q
109: docket-crossdep t16y
110: docket-capnext t17w
111: docket-legacy t185
112: docket-onboard t186
113: docket-tabrow t18k
114: docket-repostatus t18v
115: docket-coordctl t19c
116: docket-decision t1bm
117: docket-coordended t1c8
118: docket-sendback t1cc
```

### docket-dnc.28 (13 lines)

```text
3: - build docket-fallback t5h, worktree ~/dev/utils/docket-fallback, branch feat/docket-dnc.28-idle-fallback, base e090cde9a75facd578698a24c84be07e7dc60496, model openai-codex/gpt-6.3-astra, brief /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/brief.md, report /home/rpmessner/dev/utils/docket/builds/docket-dnc.28/report.md, fix rounds 0
4: - select: ready list read (4 tickets ready, all already built or in review; this ticket filed from accepted question docket-q-28d705f75f3e63b8). Gate dispatch_slice: taken as satisfied by that acceptance, not by a separate named-build approval (blueprint difference 1).
5: - prepare: claimed in_progress, stage set with docket stage.
6: - build: report received with file; review: gate re-run by coordinator, passes; no leftover windows. try-it: installed at fb3b045 and shown in the main window on dotfiles Timeline.
7: - try-it: Ryan, "look good" (2026-12-13), on the installed build in his main window.
8: - publish: pull request 46 (combined with docket-dnc.29). Stage now merge-approval.
10: ## Where the blueprint and the real flow disagreed (pilot notes)
11: 1. select / dispatch_slice: the blueprint wants a separate "launch this named build?" approval. In practice Ryan's acceptance of the question that defined the scope was the approval; a second ask would have been noise.
12: 2. Stage writes: `docket stage` edits the ticket file in the main checkout. Each stage change is an uncommitted edit that needs a branch and a pull request to become the record; I set prepare, build, try-it and merge-approval by hand and skipped review and publish. The stage is not yet a reliable record.
13: 3. try-it: the blueprint assumes a devserve preview owned by try-it-<ticket> plus a recording. For a native window the real step was: install the branch, relaunch Ryan's main window on its workspace, tell him what to look at. No recording.
14: 4. One slice at a time: the blueprint takes one slice to close-out before selecting the next. Two builds ran in parallel on the same base and were published as one combined pull request, because separate ones kept conflicting as others merged.
15: 5. merge-approval: the blueprint has the coordinator ask a confirm question naming the pull request. Ryan merges on GitHub himself, so that question is only needed when the coordinator is to merge.
16: 6. close-out: closing the ticket is another ticket-file commit, which needs its own pull request after the merge; the blueprint treats it as one step.
```

## Script migration map

- `launch.py` (retirement, design update and prepared reader): `^- ([^:\n]+): (.+)$` accepts any non-colon, non-newline key. Worktree → `worktree`, Branch → `branch`, Terminal first token → `terminal`, Tickets split → `tickets` (first → `ticket`), Author → `author`, Build name → `build_name`, Coordinator → `coordinator`, Model → `model`, Brief → `brief`, Report → `report`, Base SHA → `base_sha`, Fix rounds → `fix_rounds`, Round HEAD → `round_head`, Previous terminal → `previous_terminal`, Launch → `launch`. Presence checks on Launch/Terminal and Round HEAD → `state`. Startup, Held and Check launch → `startup`, `held`, `check_launch` arrays. Keep the original text for locked rewrites.
- `go-state.py`: `^- ([\w ]+): (.+)$` only accepts word characters and spaces in keys. Report → `report`, Branch → `branch`, Terminal → `terminal` (the script previously used the whole value as a lookup key). Keep report path and liveness checks.
- `closeout.py`: same restricted pattern as go-state. Tickets or Ticket → `tickets`, first → `ticket`; Author → `author`, Build name → `build_name`, Terminal first token → `terminal`, Worktree → `worktree`, Branch → `branch`, Base SHA → `base_sha`, Brief → `brief`, Report → `report`, Retiring design tip → `retiring_design_tip`.
- `launch.py` and `closeout.py`: `^- Design: *(.*)$` → `design` array in file order, including repeated and empty design lines.
