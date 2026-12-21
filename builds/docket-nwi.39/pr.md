## Summary

Tickets: docket-nwi.39
Design: None: nothing a user sees changes.

A ticket can be held on a project the owner parked. Until now such a hold was flagged as stalled every hour, and a coordinator may not ask for a parked project's return.

```diff
 docket hold ID --reason TEXT --waits-on <target>
   owner | instruction:<id> | condition:<...> | <ticket> | <question> | <step> | <pull request url>
+  parked-repo:/absolute/main/checkout
+    must equal a checkout key from `docket coordinator --json`     else refused
+    that project must be parked now                                else refused
+    a coordinator wait: no owner step, no recheck, no one-hour expiry

 docket hold --list --json        [ID]
+  "waits_on": "parked-repo:/…", "parked_repo": "/…"
+  "ready_to_resume": true        only after a successful read shows the park is gone
 docket stalled --json
+  "parked_holds": { ID: { waits_on, parked_repo, ready_to_resume } }   omitted when empty
```

The hold is never released by docket: bringing the project back only adds `ready_to_resume`, and the board reports `work` again. A failed Herdr read, a missing checkout, or a checkout removed from the config is not a return, and the field is left out. A second ask on the ticket is still diagnosed as a duplicate. The new kind is a row in the existing hold-kind table. CLI help and the README list it. No window change, no protected files, no lint exceptions.

## Try it

Nothing for the owner to try: coordinators use this. From a terminal: `docket hold <ticket> --reason 'waits for <project>' --waits-on 'parked-repo:<that project's main checkout>'` is refused unless that project is parked.

## Evidence

- **Before:** the new tests fail with `expected a valid wait target` and on the missing JSON fields.
  **After:** `cargo test -p docket-cli --no-default-features --locked --test stalled` passes 33: both refusals, the saved typed target with no owner step, a hold older than an hour not reported stale, board `empty` to `work` on return, the hold's bytes unchanged until released, failed reads and missing checkouts giving no signal, and a second ask still flagged.
- Removing the successful-read requirement makes the inconclusive-read test fail, so that guard is what the test holds.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at ab960327 on base ebdd0dab.

Not verified: the skills-side reader of these fields (not written yet); mixed versions.

## Merge Danger

**Door:** two-way

**Blast Radius:** holds

A docket older than this cannot parse the new wait target. A project whose records are read by an older docket on another machine should not get such a hold until that machine is updated. The JSON fields are additive.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
