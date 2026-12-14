# docket-4bo.6 — read-only far window

The prototype is ready for the owner’s trial after guided Mac setup. **884 ms median, 1,151 ms worst** for a complete snapshot. All 21 measured refreshes succeeded. This does not establish whether decisions feel fast: Go was empty, the 11 questions were answered, and only Pull requests had live content. No seeding, far setup or owner actions. The owner’s verdict remains open.

## Try it

```sh
/home/rpmessner/dev/utils/docket-farview/target/debug/examples/farview --machine work_mac --repo dev/utils/docket
```

Native GPUI example, not a web preview. No unit, URL, database, seed, walkthrough or video. Rebuild from this worktree with `cargo build -p docket-window --example farview --locked`.

- Look for `work_mac` and `REMOTE / READ ONLY`. Go shows approved work and its progress; Questions shows open and set-aside decisions; Pull requests shows live open PRs with branches, URL and body as text. Scroll to read. No changes can be submitted.
- Under the machine name: last refresh in ms and age of the last successful snapshot. Refresh at top right or wait about ten seconds after a read finishes. All tabs reuse the snapshot. Errors keep the old content, age and reason.
- Judge time to the first useful screen, whether switching/scrolling stays responsive during Refresh, and whether the age is acceptable when a decision changes on the Mac.
- Timings append to `${XDG_STATE_HOME:-$HOME/.local/state}/docket/farview-work_mac.jsonl` on this machine. No payloads, addresses or repo paths in the log.

## Measurement

`evidence/state/docket/farview-work_mac.jsonl` next to this report: one capture refresh and 20 window refreshes, 63 outer commands. Per refresh: three parallel `hc exec --on work_mac --cwd <repo> --timeout 15 --json -- …` calls. Wall time surrounds each hc process; far time is `ms` from the envelope. Whole is local wall time through join, decode and parse, excluding log append and painting. Not a sum. The Go read dominates; `stalled` itself looks up live work and PRs in addition to the explicit PR read.

| Command | Wall median / worst ms | Far median / worst ms |
| --- | ---: | ---: |
| `docket stalled --json` | 883 / 1150 | 869 / 1144 |
| `docket question ls --json` | 138 / 179 | 124 / 143 |
| `gh pr list --state open --limit 1000 --json number,title,url,isDraft,baseRefName,headRefName,body` | 521 / 648 | 508 / 613 |
| Whole | 884 / 1151 | — |

Discovery outside the sample: `docket --version` (0.1.0), `docket help`, `docket help ls`, `docket ready --go --json` (no cwd: outside checkout), the two docket reads above and `gh pr list --json number,title,url,isDraft,headRefName,baseRefName,body` in the checkout. The coordinator authorized gh as a read-only fallback. No far window or file service. The coordinator confirmed no far holds or store; recheck before using in a clone with holds, since docket’s own repository reads can expire holds (4bo.2). This is not a filesystem sandbox.

## Scope and gaps

`crates/docket-window/examples/farview/{main,reader}.rs` only, plus coordinator-supplied ticket records. A separate GPUI example costs less and avoids local Shell installation, watches, writes, notices and the control socket entirely. No dependency or normal window change. One explicit checkout, not machine-wide discovery. No owner controls, local evidence viewer, notifications, rendered Markdown, history or action parity.

- Go: stalled gives all Go titles/IDs and one accounting reason, not the window’s full ready/waiting/building grouping, pickup, direct/inherited source, priority, blockers, hold targets, linked steps/questions, coordinator, build slots/limits, unclaimed and batch eligibility. A proposed `docket snapshot go --json` should join those fields and read-health indicators per ticket/repo, without cleanup writes. Some subsets exist separately via ready, lists and capacity.
- Questions: full records available. This display uses title, subject, status, kind, ask, options, recommendation and evidence references; omits asker, timestamps, history and answered records deliberately. Evidence contents/previews need a bounded `docket evidence show --json` returning typed content or a failure per reference.
- Pull requests: no open list in installed docket. Suggested `docket pull ls --json`: the gh fields above plus head OID, creation, checks, mergeability, changed files, linked tickets, approval, send-back and delivery state, with read health. Only the listed gh fields are rendered; links are text. The three reads are not transactional. A failed read rejects the refresh as a whole.

## Verification and review

Commits `0d916a0`, `16e3a68` on `feat/docket-4bo.6-remote-readonly`; clean diff check against `2da1015206a2d5bdc592a6b3d8db8ce732cb1128`. First commit attempt blocked by missing blocker ticket; coordinator supplied tickets and instructed staging unchanged; both commits passed hooks. Main checkout `docket check` valid, existing stale Go and deprecated coordinator warnings.

- Standards: important finding fixed in `main.rs::refresh`: consume `Fetch` / `Install` effects explicitly, not just transition success. Initial clippy color literal warnings fixed. Kept the transport at a single fakeable seam, no general remote service.
- Spec: thin queues left a coverage gap; added populated progress/decision parser checks. Red first (reader missing), then `cargo test -p docket-window --example farview --locked`: 5 passed. Tests cover exact read-only argv, permitted effects and busy refusal, invalid envelope contents/inner failures, link failure with retained snapshot and 40 s age, and populated rows. No live transport in tests. Owner usability deferred as agreed.
- Risk: no public API/config or local UI entry change. Fake transport rejects any command outside the allowlist; live log verifies three reads per sample. Single in-flight refresh; failed samples do not overwrite good data. Rejected option-like repo input. Remaining limitations: duplicate PR lookup, stale whole snapshot on partial failure, no guarantee of hold-free reads after setup, no outage test on a real link. No open critical or important code findings.
- GPUI captures: `evidence/{go,questions,pulls}-{658,1198}.png`, montage `evidence/views.png`; final rebuild repeated under `evidence/final/` (six PNG dimensions verified, separate 952 ms sample). Affordance review: Refresh is distinct, selected tab underlined, machine/age visible, controls discoverable at both widths. Minor: long raw PR text requires scrolling; no interactive links. Scratch PID 4192994 on silent workspace 15 closed after matching isolated state; no scratch clients remain. Runtime directory unchanged. Herdr terminals t1g0, t1g1, t1g2, t1g5 all exited; coordinator owns removal.

Final `RUST_TEST_THREADS=4 scripts/gate.sh` (t1g5) exit 0, after review fixes. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (448 tests, 0 expectations)
Ran 10 tests in 0.267s
OK
```
