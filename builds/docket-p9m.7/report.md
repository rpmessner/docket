# docket-p9m.7: merge friction, 2026-12-05 to 2026-12-19

Local records only: git history, `docket pull sent-back --json`, approval records under `.git/docket/approvals`, `docket hold --list --json`, `tickets/`, `builds/`, and `gh pr list/view`. Read at 2026-12-19 19:32 UTC.

**Effective window is 2026-12-12 to 2026-12-19.** No repo has a commit between 12-05 and 12-11. The last earlier commits are skills 11-22 and dotfiles 11-20, and docket's history starts 12-12. GitHub PR numbering in all three repos starts 12-13.

## Numbers

| Measure | docket | skills | dotfiles |
|---|---|---|---|
| PRs opened (12-13 to 12-19) | 415 (393 merged, 4 closed, 3 open) | 231 (all merged) | 136 (all merged) |
| PR target | 333 work branch `feat/docket-dnc.37.3-split-desk`, 66 main, 1 other | main | master |
| **1. Sent back for conflicts** (from 12-13) | 26 records on 23 PRs | 9 records on 8 PRs | 0 |
| Sent back for other reasons (checks or design gaps) | 18 records on 15 PRs | 0 | 1 (#80, checks) |
| Base merged into a feature branch (merge commits off the base line) | 598 | 132 | 56 |
| Merged PRs that needed at least one base merge | 275 of 403 (68%) | 105 of 231 (45%) | 44 of 133 (33%) |
| Merged PRs with 3 or more base merges | 64 | 5 | 2 |
| **2. Build rounds only to merge the tip or retake pictures** | 12 | 2 | 0 |
| Rounds where a tip merge was one step among other work | 13 | 4 | 0 (5 later-round briefs and 4 messages in total) |
| All later rounds (brief-rN with N≥2, plus message-rN) | 115 | 27 | 9 |
| **3. Owner approval to merge, at the merged head** (from 12-15) | n=237: median 0.8 min, p90 11.5 min, max 147 min, 6 over 60 min | n=148: median 0.3 min, p90 3.8 min, max 111 min, 1 over 60 min | n=49: median 0.5 min, max 9 min |
| PRs approved more than once (head changed after Approve) | 16 merged + 2 open, 51.7 h in total from first Approve to merge or now | 5, 3.3 h in total | 1 (#93), 0.4 h |
| **4. Merge-order holds open now** | 2 (nwi.13 → #415, nwi.14 → #399), plus 1 start-after-merge (nwi.15) and 1 tip-recapture hold (6wr) | 1 start-after-merge across repos (sk-sj4 waits on docket-nwi.13) | 0 |
| Ticket notes with merge-order wording | 4 real orders (nwi.13, uh3, sh3.7, p9m/p9m.5 describing the problem) | 1 (sk-rwl: "Merge only after docket-uh3 merges") | 0 (2 matches, both about guard wording) |
| **5. Work branch drift from default** | work branch 1,544 commits ahead of main and 5 behind; 638 of those commits are merges | none: PRs target main | none: PRs target master |

## How each was counted, with examples

**1. Sent back.** I read `docket pull sent-back --json`. The record is per host, so it returns the same 55 records from every repo. Records with a non-null `conflicts_with` count as conflicts. Docket's records all conflicted with the work branch; skills records conflicted with main. Per day for docket: 12-14: 4, 12-15: 11, 12-17: 5, 12-18: 3, 12-19: 4. Examples:
- docket #182 and #139: 2 conflict send-backs each.
- docket #305: 2.
- docket #344, #350 and #351 were sent back in the same second on 12-18.
- Open: #399 and #415, sent back 12-19.
- skills #166 (2), #158, #171 and #218.

The "base merged" rows are a broader measure. They count merge commits that bring the base (work branch, main or master) into a feature branch, whether or not anyone sent the PR back. A coordinator often merges the tip before publishing, and that leaves no sent-back record. Two counts:
- Per repo: merge commits since 12-05 that are not "Merge pull request" commits, are not on the base's first-parent line, and whose second parent is on the base.
- Per PR: for each `Merge pull request #N` commit, the non-PR merge commits in `^1..^2`. Docket excludes #67, #162 and #177, which are work-branch → main PRs.

Heaviest examples: docket #182 and #45 (11 each) and #186 (10); skills #151 (5) and #166 (4); dotfiles #134 and #59 (3 each). Docket per day: 12-13: 92, 12-14: 151, 12-15: 77, 12-16: 37, 12-17: 112, 12-18: 56, 12-19: 68.

**2. Tip-only rounds.** For each round I read the `## Goal` and `## This round` sections of `builds/*/brief-rN.md` and `message-rN.md`. `loop.md` records no reasons for rounds. A round counts as "only" when its stated work is to merge the moved tip, resolve conflicts, or retake captures at the new tip, with no product change.
- Docket's 12:
  - a05 r6: "Publish requires every picture retaken at the current tip … No code changes."
  - u0h r4: "The integration branch moved nine merges … No other changes."
  - vfg r2: "Publish refused: the captures must be retaken against the current integration tip."
  - lqi.3, lqi.6, lqi.9, lqi.12, lqi.13 and lqi.15 r2: "this round brings the branch up to the current integration branch so it can be published"; they were several hundred commits behind.
  - 4bo.16 message-r2 and r3: recapture on the current base, twice in one day.
  - tc8 message-r1: resolve conflicts with #276.
- Docket rounds with a tip merge folded into other work: a05 r4 and r5, nwi.10 r2, nwi.14 r2, s8y r4 and r5, 4kb.16, 4kb.17, 4kb.18 and 4kb.19 r2, y88 r2, 4bo.16 message-r1, lqi.16 r2. 4kb.17 reads: "Still to merge, each returning for one more merge of the tip".
- Skills' 2: sk-e21 r2 and sk-s2a r2 ("Merge main … and resolve the conflicts; your review passed otherwise").
- Skills rounds with a tip merge folded in: sk-p8u, sk-uxi, sk-xr6.3 and sk-xr6.10 r2.
- Dotfiles has none; its only hit, dot-dev r3, is a policy text about conflicts.

**3. Approval to merge.** I joined the approval records `.git/docket/approvals/rpmessner/<repo>/<pr>/<head>.json` (`by: owner`, `source: window`) to `gh pr list` `mergedAt` and `headRefOid`. Every merged PR had an approval at its merged head. The latency runs from the last approval at that head to `mergedAt`.
- The six docket PRs over 60 minutes are #298 to #304: approved 12-17 14:42 and merged in one batch at 17:08, about 2.4 h later. No record says why.
- "Approved more than once" means approvals at two or more heads, so the PR moved after an Approve, usually for a tip merge.
  - Longest docket waits from first Approve: #351 12.5 h, #296 9.1 h, #305 4.7 h (3 approvals), #302 3.8 h and #396 3.1 h.
  - Still open: #399 7.7 h and #415 4.6 h, both on merge-order holds.
  - 11 of the 16 merged re-approved docket PRs also have a conflict send-back.

**4. Holds.** `docket hold --list --json` shows only current holds; past holds are not kept.
- Merge-order holds: docket-nwi.13 "Merge only after skills sk-vk9 lands" (across repos) and docket-nwi.14 "Merge after nwi.13".
- Most of docket's other 19 holds are slot waits, not merge order.
- Merge-order holds in notes and messages:
  - docket-uh3 / sk-rwl: launcher change "merge after docket-uh3" (across repos).
  - docket-sh3.7: "If #382 (docket-a03) merges first…".
  - 4bo.16 message-r3 (12-16), a freeze: "I am holding every merge until this is published, so the base will not move again."

**5. Drift.** I compared the first-parent tips of `origin/main` and `origin/feat/docket-dnc.37.3-split-desk` at the end of each day:

| End of day | Work branch ahead | Behind |
|---|---|---|
| 12-13 | 213 | 0 |
| 12-14 | 101 | 3 |
| 12-15 | 478 | 5 |
| 12-16 | 673 | 5 |
| 12-17 | 1,071 | 5 |
| 12-18 | 1,276 | 5 |
| Now | 1,544 | 5 |

The work branch went into main three times, all on 12-14 (#67, #162, #177). Main's last change is #207 (12-15, docket-dpw). Since then 234 PRs have merged into the work branch and none reached main. #416 (opened 12-19 19:27, 100 commits, +247,985/−6,679, mergeable) moves the work back to main.

## Gaps

- **Window:** nothing exists before 12-12 in any repo. Sent-back records start 12-13 (`docket pull sent-back` shipped then), and approval records start 12-15. Before 12-15 there is no approval time, so 70+ early docket PRs have no latency.
- **Sent-back undercounts conflicts:** a coordinator who merges the tip without sending the PR back leaves no record. The base-merge counts are the better measure of total sync work, but they also include merges done routinely before publishing, not only conflict fixes.
- **No "blocked" reason or time is recorded:** approved-but-blocked time is inferred from re-approvals and open holds. Nothing records why a PR waited after Approve; #298 to #304 waited 2.4 h with no record.
- **Holds have no history:** only current holds are readable, so past merge-order holds come from ticket notes and messages only. Notes are free text; matching used the phrases "merge after", "merge order", "merge only after", "merges first" and "holding every merge".
- **Round reasons are free text in briefs, not data:** `loop.md` has no round reason field, and early rounds (dnc.*, 12-13) have no "This round" section. Classifying rounds as "only" or "folded in" was my judgement from the brief text.
- **Skills and dotfiles have no integration branch**, so measure 5 does not apply to them.
- GitHub review and comment timelines were not used: approval lives in docket records, not in GitHub reviews.
