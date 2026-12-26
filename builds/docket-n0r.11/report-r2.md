# docket-n0r.11 report, round 2

Branch `feat/docket-n0r.11-pull-size`, HEAD `529f017efb28f7c8b665690aa21c9b63100b7c14` (on top of 7c17ce2f). Not pushed.

## What changed
The size sum now leaves out change documents under `builds/`.

- **Path rule reused:** `records::is_record`, the records-only rule's path test. It is a path whose first component is a listed root and which has no empty, `.` or `..` component. I factored its body into `under_any(path, roots)`. `is_record` calls it with `["tickets", "builds"]`, unchanged. The new `is_change_document` calls it with `["builds"]` only, so `tickets/` files still count toward size. The `builds` name is now one shared constant, `CHANGE_DOCUMENTS`.
- `merge_settings::changed_lines` skips a file when its path, and its previous path if renamed, are change documents. So a pull request of only `builds/` files has size 0. A counted file without counts still makes the size unknown. A `builds/` file without counts is ignored.

## Test
- `pull::receipt::store::tests::change_documents_under_builds_do_not_count_toward_the_size`:
  - 50 code lines plus 400 lines under `builds/docket-x/` merges under the 800 limit.
  - 900 code lines plus those documents still waits.
  - A `builds/` file with no counts is ignored.
  - A pull request of only `builds/` files merges, with size 0.
  - A code file without counts is still unknown, so it waits.
- The earlier size tests still pass.
- The focused `cargo test -p docket-core --lib size` run passed 8 of 8.

## Gate
`closeout.py gate docket-n0r.11` was run once from the main checkout (terminal t86s, exit 0) at HEAD 529f017e: `gates feat/docket-n0r.11-pull-size: ok`. It recorded these three gates, in this order:
1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
2. `python3 -B -m unittest discover -s .agents/skills/verify-merge`
3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`

## Review notes
I reviewed the diff myself, with no subagents.
- **Standards:** no second path test. The change to `is_record` only extracts its body. Behavior and the `only_records` callers are unchanged.
- **Spec:** it matches the round-2 text. `builds/` files are left out of the sum, and unknown counts on counted files still make the size unknown.
- **Risk:** a rename from a code path into `builds/` still counts, because both sides must be change documents to be skipped. This is the stricter choice.
- **Unverified:** no live GitHub read this round. The earlier live read of pull 611 is the coordinator's.
