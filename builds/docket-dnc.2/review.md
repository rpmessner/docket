# docket-dnc.2 review

Base: `0d7fdbabf4add023761ccc58cd404f1cfc4e211b`.
Reviewed commits: `f959d3f`, `c478097`, with fixes rechecked in `fd2b0c1` and `69378a1`. Same-session review; no child agents.

## Standards

No Critical or Important findings. Core owns parsing, canonical encoding and graph queries; CLI owns terminal output. Dependencies point inward. No lint exceptions were added. The one protected change is the Zlib licence addition approved by Ryan and relayed by the coordinator, committed separately.

The pure canonical printer is required here for the property and byte-round-trip checks; it does not expose a write command. The optional outer `kind` field preserves absence versus explicit null for JSON parity.

Declined to judge: status transitions and local-date generation belong to dnc.3 by the coordinator's explicit scope decision. Config discovery across repositories and `--all` belong to later work. Tool-enforced rules were checked by the gate rather than duplicated here.

Verdict: Ready on Standards.

## Spec

Important, fixed after review: `crates/docket-cli/src/main.rs` returned exit 0 when an invalid command's diagnostic hit a closed stderr pipe. That turned failure into success. A subprocess regression reproduced exit 0; the handler now retains exit 2 even when it cannot report the error.

Important, fixed after review: the argument parser initially refused `--status=closed` and `--type=bug`, which foreman accepts. The new subprocess test failed against docket and passed against foreman before the parser fix. Both filter spellings now use the same path.

The commands implement current-checkout discovery, piped JSON, terminal text, exact status/type filters, natural collection order, parent-based trees and ready filtering. The parser rejects the hold status rather than mapping it. Stored dates remain unchanged. Local-date generation and its old/new test were moved to dnc.3 by the coordinator, not completed here.

The property suite checks canonical encoding without adding write verbs. The machine-dependent differential and corpus oracle are opt-in; default tests use temporary fixture repositories.

Declined to judge: `--all`, user configuration, `docket.toml`, write verbs, stage and status transitions are outside this build's agreed scope. Final live verification passed 973 tickets in eight repos. All four read commands measured below 7.4 ms in the release run.

Verdict: Ready. Both fixes and the final empirical checks passed.

## Risk

Safety fact: reads do not rewrite tickets, and the core's decoded facts match the existing tool on the measured corpus. Proof level 4: the differential runner compares every field and hashes the files before/after; the independent canonical oracle passed 973 files (877 byte-identical, 96 noncanonical). The final differential run passed all 973 tickets, with only the approved corpus differences.

The pinned yaml-rust2 0.11.1 loader rejects duplicate mappings (`src/yaml.rs:221–225`); our command regression also checks this. A scratch-repo probe compared CRLF, empty parent, block lists, comments, folded/literal scalars, single quoting, optional null kind, kind values and three integer spellings against foreman. Thirteen cases matched, and every input file stayed byte-identical.

One confirmed outside-corpus difference: YAML aliases resolve normally in docket, while foreman rejects a list alias used as `supersedes`. No corpus ticket uses aliases. The coordinator explicitly approved retaining normal YAML support and documenting the difference. A permanent subprocess test covers it.

Cleared risks: filename/id disagreement, unknown/duplicate fields, invalid dates and list types, missing graph references, both cycle kinds, cyclic ancestors, symlink tickets/directories, mixed prefixes, and deriving hierarchy from dotted ids. Files are read as UTF-8, never lossily decoded. No ticket text is executed.

Remaining limits: pathological YAML expansion or extremely deep valid parent chains were not stress-tested; tree construction/serialization is recursive. Reads do not promise a transaction across concurrent edits. The writer protocol, and validation of caller-mutated public `Ticket` values before publication, belong to dnc.3. No source ticket files were written in this build.

Declined to judge: crash recovery or atomic multi-ticket writes (there are no write commands), window behaviour and non-Linux execution. Cheapest pre-merge check: `scripts/gate.sh`, then the explicit differential and corpus commands in the report against the published branch.

Verdict: Ready. Final parity, timing, and the post-review gate passed. Two Important Spec findings were fixed; no open Critical or Important findings in Standards or Risk. No independent reviewer was used, as instructed.
