# Review and close-out

Feature commit `1a1d2a6e`, verified at branch head `6a29b5f6` after merging main `4991b79b`.

- Scheduled cards save the pull request link and wait reason. The live verdict clears the approval wait for the current head, and a new unapproved head blocks again. `docket pull record-gate` records failed checks without changing the merge guard's verdict or its project rules.
- Once `docket pull show` sees the verified merge, the card stays in Review. Use an existing `docket hold` if install or release cannot proceed. In the main checkout, `docket close <ticket> --reason '<what was verified>'` confirms close-out, moves the card to Done and clears dependents whose last blocker is finished.
- Foreman frees the slot at merge but leaves the ticket open if a required install or other post-merge step applies. Otherwise it closes at merge as before. The coordinator verifies any external release; there is no new release runner. The board stays off, and Home, Triage and Backlog are unchanged.

## Verify

In the build worktree, run the two scratch workflows:

```sh
cargo +1.101.0 test --locked -p docket-cli --no-default-features --test receipt a_scheduled_pull_waits_for_the_current_head_and_close_out
cargo +1.101.0 test --locked -p docket-cli --no-default-features --test connect foreman_hands_off_a_required_install_without_closing_or_holding_the_slot
```

Both passed, along with the column transition test. Before the implementation, the receipt test failed because the unapproved card stayed In progress instead of moving to Blocked.

On Rust 1.101.0, the final gate passed formatting, Clippy and the warnings-denied no-desktop build. Workspace tests ran 2,833 passes and one failure: `owner_unfixable_picture_offers_send_back`, at `saved.is_some()`. The same test failed at the same assertion in a clean `e3564807` main archive with a private empty data folder, and #700 did not touch that test. Cargo deny, lint floor, text guard, script tests and Mac tests passed when run separately after the gate stopped. `docket check` had no errors. Logs: `/var/tmp/docket-uba4.Fwe6vZ/after-700/`.
