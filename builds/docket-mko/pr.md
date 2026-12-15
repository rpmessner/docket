## Summary

You can park a whole project. It leaves the top bar and its counts, gets no notices, and no new work starts there until you bring it back. Before, a project you were deliberately not working on kept its badges and read as a fault ("unreachable", "no coordinator").

```text
project picker
  beta  (1)                     Park   Pin
  Parked
    alpha                       Bring back        <- still opens; footer reads "alpha · Parked"

while parked
  top bar, badges, "+N more", All projects     gone        (tickets, questions, steps, Go)
  Pull requests tab                            still listed, labelled with the project   (your answer)
  a build already running                      left running and still counted            (your answer)
  notices (ready, question, desktop)           none
  docket coordinator --json                    {"source":"parked"}     no address, no fallback, no warning
  docket stalled --json                        {"tickets":[],"skipped":[]}
  docket capacity --json                       "status":"parked", "next":[]    never dispatch, even with free slots

docket park --owner | docket unpark --owner    the same action from a checkout; refused without the owner flag
stored in the user config (`parked`), not in Git; tickets, Go marks, questions and pins are untouched
```

## Try it

After the coordinator installs this: open the project picker and click **Park** beside a project that has waiting items. Its top-bar button and counts disappear. It is listed under **Parked**; click it to open it, and the footer names it as parked. Under **All projects** its tickets and questions are gone but its pull request is still on **Pull requests**. Click **Bring back**: everything returns, including its pin.

## Evidence

- Tests with a scratch config, scratch repos and fake Herdr: the commands are refused without the owner flag; all three reports for a parked project; a running build still counts; no ready, question or desktop notice with a live coordinator; bringing back restores eligibility. A held config lock refuses the edit; other settings and comments in the config survive.
- Rendered tests at 658 and 1198 drive both actions (`parked_`).
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/1843526faea05a3aaacb8309fc60752661dc8ae4/docket-mko/1198-before.png?raw=true) alpha has three badges and a top-bar button; Local counts 4 | ![after](https://github.com/rpmessner/docket/blob/1843526faea05a3aaacb8309fc60752661dc8ae4/docket-mko/1198-parked.png?raw=true) alpha is under Parked with Bring back; the top bar shows only beta; the footer says "alpha · Parked" |
| ![before](https://github.com/rpmessner/docket/blob/1843526faea05a3aaacb8309fc60752661dc8ae4/docket-mko/658-before.png?raw=true) narrow | ![after](https://github.com/rpmessner/docket/blob/1843526faea05a3aaacb8309fc60752661dc8ae4/docket-mko/658-parked.png?raw=true) narrow |
| new | ![after](https://github.com/rpmessner/docket/blob/1843526faea05a3aaacb8309fc60752661dc8ae4/docket-mko/658-pulls.png?raw=true) All projects, Pull requests: the parked project's pull request still shows, labelled "alpha" |

**Not verified:**
- Nothing was parked for real; no real config was touched.
- A notice already sent before parking cannot be recalled. An open window picks up a park made from the command line at its next refresh.
- The pull request row of a parked project is labelled with the project name but does not say "parked".
- The captures predate the build limit change, so their footer still reads "no limit configured".

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

New values in three JSON reports that the skills repo reads (`source: "parked"`, capacity `status: "parked"`). An older skills checkout treats an unknown coordinator source as unreachable, which is today's behaviour, so nothing gets worse before it is updated. The skills coordinator has the names.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
