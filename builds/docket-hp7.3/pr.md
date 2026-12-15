## Summary

docket can read a build's loop record as data. You asked to "critique our integrations with our various python scripts and see if things can be brought inside the app"; three scripts each parsed `loop.md` with their own regular expression, and two of the three disagreed.

```diff
 who reads builds/<ticket>/loop.md
-  go-state.py   its own pattern
-  launch.py     a different pattern
-  closeout.py   its own pattern
+  docket doc show loop <ticket> --json   one parser, in docket-core
 who writes it
   launch.py (unchanged; docket never writes it)
```

The output has the ticket, terminal, worktree, branch, round, state (`prepared`, `launched`, `round launched`) and the dated entries. A line it does not understand is returned as unknown with its line number, never guessed. A missing or malformed file is an error. The scripts are not changed here; the skills repository switches over separately.

## Try it

After this is installed, from the docket checkout: `docket doc show loop docket-hp7.3 --json`. It prints one JSON object with the terminal and branch that build ran in.

## Evidence

- **Before:** no docket command.
  **After:** run over every loop record in this repository: 127 of 127 returned JSON; 124 parsed in full (113 launched, 7 with a fix round, 4 prepared); 3 hand-written ones returned 133 lines as unknown, with their text, and no errors.
- Tests: six for the parser, five through the real binary (missing file, malformed file, success, input left unchanged).
- `scripts/gate.sh` exited 0.

**Not verified:** nothing calls the command yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One new read-only command.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
