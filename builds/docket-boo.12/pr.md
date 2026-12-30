## Summary

A hold can now wait for a named machine. Home groups it under **Blocked → Dates and machines**, next to date holds.

```text
docket hold <id> --reason '<why>' --waits-on machine:<name>
  check <name> against the machines Herdr knows      # unknown name → refused
  write the hold's reason to tickets/                 # public, as before
  write the machine name to the private Git-common records
Home → Blocked → Dates and machines → <name>  · 1 held
docket release <id>                                    # clears both
```

- **Older dockets:** a docket without this change still reads the ticket as held, with its original reason.
- **Privacy:** the machine name never goes into tracked files, so a public project gets no private machine or project name. Only reads on your own machine show it.
- **Help:** `docket hold --help` lists the new form. `docket contract` is unchanged.

Tickets: docket-boo.12

## Try it

In an approved scratch ticket's checkout, run `docket hold <id> --reason 'Run macOS checks' --waits-on machine:<name>` with a name from `hc machine ls`. Home shows the ticket under **Blocked → Dates and machines** with the machine's name. `docket release <id>` clears it. A name Herdr doesn't know is refused.

## Evidence

Home for one project, made-up data, in a private Sway session at 1440 × 1000. The ticket waiting for a machine moves from **Other reasons** into **Dates and machines**, under the machine's name.

- **Before** (main `69088bbd`): ![before](https://github.com/rpmessner/docket/blob/ce55de8f5763406bde70383e587bd8da2ea24a9e/docket-boo.12/machine-hold/build-before.png?raw=true)
- **After** (`a41e2179`): ![after](https://github.com/rpmessner/docket/blob/ce55de8f5763406bde70383e587bd8da2ea24a9e/docket-boo.12/machine-hold/build-after.png?raw=true)

Checked in a scratch project:

- The new CLI accepted a known machine that was disconnected, and refused an unknown name.
- The baseline CLI still showed the ticket as held, with its original reason.
- A later plain hold did not pick up the old machine data.
- Holding and releasing left the public fixture's tracked files unchanged.

`scripts/gate.sh` on Rust 1.101.0 stops at Clippy, with the same eight findings as main (fixed separately by docket-cc1). Everything else passed:

- both builds;
- all 2,799 workspace tests;
- `cargo deny`, the lint floor and the text guard;
- the Python suites;
- `docket check`.

## Merge Danger

**Door:** two-way. The machine name lives only in private records, and older dockets still read the hold.

**Blast Radius:** small. It touches holds, the causes list, and the row in Home's Blocked lane.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
