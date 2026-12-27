## Summary

```diff
 docket settings show | change
+  install = always | risky | never | template   (never < risky < always, strictest last)
   templates: Production, Personal, Prototyping -> install = always
 docket repo rules <ticket> --json  answer.stages[]
   … integrate
+  {"stage":"install","applies":<bool>,"why":{"setting":"install","value":"always|risky|never","risks":[…]}}
   close-out
```

Tickets: docket-n0r.13

Decision 12 of the settings spec lets install be turned off or limited to risky changes; skills' close-out (sk-04s.12) skips an install when the install row says it doesn't apply. Docket had no install setting or row, so that skip could never fire. All three templates default to `always`, which keeps today's behaviour; decision 12 sets no install default. Like the other stages, `repo rules` reads the factory type's values until docket-n0r.10 moves projects onto saved settings, so a saved override changes nothing yet.

Under `risky`, close-out's call has no pull facts (it runs after the merge, without `--pull`), so a risk that needs them is unknown, not absent, and the install runs. It skips only when every checked risk can be decided and none matches.

## Evidence

- **Before:** `settings show` had no install value and `repo rules` went from integrate straight to close-out.
- **After:** CLI `install_can_be_turned_off_and_restored_from_history` and `repo_rules_reports_the_factory_install_rule_until_settings_activation`; core `install_serializes_after_integrate_and_uses_post_merge_risks` (always, never, risky with clear, matching or missing facts) and `missing_pull_facts_only_count_for_checked_install_risks`; window `install_preview_uses_plain_words_without_an_install_control`. `scripts/gate.sh` passed at the pinned head.

Nothing to try in the window: the settings screen's Install row is unchanged (a follow-up). The command line shows it: `docket settings show --json` in a scratch project.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Additive: settings documents and rule copies without `install` still read. Older strict readers may reject new documents that contain it. The window's changed count includes install, and its preview names it in plain words. No approval or merge verdict changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
