# Should we block builds on collision checks for a week?

**Recommendation: keep score-only and fix measurement first.** The week confirms that conflicts cost us rework. It does not show that blocking at launch would save more time than it costs.

| Project | Send-backs / landed PRs | Per 100 landed | Earlier baseline |
| --- | ---: | ---: | ---: |
| docket | 17 / 143 | 11.89 | 6.45 |
| skills | 26 / 135 | 19.26 | 3.90 |
| dotfiles | 0 / 25 | 0 | 0 |

**What blocking might prevent.** I checked all 43 send-backs against the start records. Of those send-backs, 23 trace to starts the rule would have refused for lack of a usable list of open PRs. Six trace to starts it would have refused for incomplete file lists while other work was in flight. None of those verdicts named a shared file. The other 14 had no comparable start. We can't say that blocking would have prevented any of the 43 send-backs. In a separate replay, one pair of later docket changes did conflict on a predicted shared file. That's a reason to keep testing, not a count of conflicts saved.

**What blocking might delay.** Four tested pairs of later changes merged cleanly despite a predicted shared file. Those tests don't tell us which jobs were disjoint at launch. The week-end report had no idle-slot numbers. A separate replay of the capacity snapshots we do have removed some real grants and found no replacement grants on those reads. It can't tell us how the queue would have changed over the week. The records also never show a predicted wait clearing in the same queue cycle, so neither typical nor long waits can be estimated.

Before trying enforcement, record when a blocked job becomes eligible again, tie each PR to its original build start, and capture a fresh score-only week with complete capacity coverage. Use that week for comparison, not the older baseline above.

**What do you want to do?**

1. **Enforce for one week.** Learn from real delays and conflicts, at the risk of holding builds just because their inputs are missing. Compare against the score-only week with those limits stated. Turn blocking off after a week or sooner if it strands work. The switch keeps the logs and leaves merge rules alone.
2. **Keep score-only and fix measurement first (recommended).** Keep current grants while we collect enough evidence to compare conflicts prevented with work delayed.
3. **Stop.** Close the pilot without enforcing or spending more time on measurement. Keep the evidence.

[Audit and measurement details](report.md)
