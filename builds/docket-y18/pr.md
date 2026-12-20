## Summary

Tickets: docket-y18
Design: Specified: the owner described the look
Visual change: docket-y18/answer-always: an "Always give this answer" checkbox beside Send answer on text questions, and beside the option heading on choice questions

> refuse an exact repeat of an answered question and show the earlier answer

```text
docket question new (text, choice or confirm)
  same ticket, same title and ask (edges trimmed), already answered
    -> refused: prints the earlier answer and its ID; nothing filed
  any ticket in the project, matching a standing (Always) answer (text or choice only)
    -> refused: prints the standing answer and its ID
       (+ "Earlier answer on this ticket: ID" when that differs)
  withdrawn questions, different wording, design / multi / review questions -> filed as today
```

Always is offered only on this machine's Questions tab, not on the paired-machine form, and never on confirm questions, so a standing answer can't approve a merge or a Go.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 667faf0194c08eec4b544ed306e4ed4df68601a6

- **Before:** the exact-repeat test filed a second question and exited 0; the standing test rejected `--always`; the tie test printed the local answer.
  **After:** all pass; the CLI suite passes 42/42. A core test rejects Always on a pull acceptance, and the approval closure passes with its projection unchanged.
- Window tests check the checkbox's placement, mouse and keyboard submission, and that it's absent on confirm and multi questions. Older test fixtures that accidentally re-filed the same question now ask distinct ones.
- Gates exit 0 at 667faf01 on base 9d4c274f: `scripts/gate.sh`, the verify-merge unit tests, and the full `verify-merge.py` run against the local hooks and the Pi guard.

## Merge Danger

**Door:** one-way

**Blast Radius:** question records

Once an answer is saved with Always, a docket built before this change refuses to read that question file. Every machine reading this project's records needs a docket with this change first; work_mac's update is already a pending owner step (docket-s-9b2c634bb0e5d1af). Rolling back after Always has been used needs the flag removed from those files.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
