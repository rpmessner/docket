## Summary

```text
Projects menu
  This machine · [Model defaults]        (above the filter)
Model defaults page (whole machine, no project overrides)
  Builds         <model picker>   Used unless you pick a model for that build.
  Coordinators   <model picker>   For project and global coordinators.
  Chats          <model picker>   Automatic: Opus for owner chats, Sonnet for issue chats
  limited or missing choice -> notice names the model that starts instead; saved choice kept
  save failed -> edit kept, saved choice named, Retry save / Discard changes
  Running sessions keep their current model.
docket model-defaults show [--json] | set builds=… coordinators=… chats=… --owner
```

Tickets: docket-n0r.15
Design: docket-n0r.15 docket-q-fd4677ba1c0914be 9e22db475220e68c429cf985036d167761de6bf1064377b53d52f0fb4716ece5 A: build as drawn
Visual change: docket-n0r.15/entry-1600: "This machine · Model defaults" at the top of the Projects menu
Visual change: docket-n0r.15/everyday-1600: the Model defaults page with three choices
Visual change: docket-n0r.15/failed-1600: a failed save keeps the edit and offers Retry or Discard
Visual change: docket-n0r.15/limited-1600: the saved build model hit its limit; the page names what starts instead
Visual change: docket-n0r.15/missing-1600: the saved build model isn't on this machine; same notice
Visual change: docket-n0r.15/everyday-800: the page in a narrow dark window
Visual change: docket-n0r.15/failed-800: Retry and Discard fit in the narrow window
Visual change: docket-n0r.15/limited-800: the limit notice in the narrow window

The owner chooses the default model for builds, coordinators and chats in one place. The page and the command share one store and one resolver, which accounts for dispatch's usage limits and fallback order, so the page shows the model the next session would really start on. Only the owner can change the defaults; agents are refused (docket here, and the dotfiles guard dot-95t for the machine-wide write). Coordinators and chats only offer harnesses with guards.

## Try it

Install, then open Projects: "This machine · Model defaults" is at the top. Click Model defaults (or Tab, then Enter). Change Chats to Claude Sonnet 5.5 and click Save changes: "Model defaults saved." Go Back and reopen: Chats still shows Sonnet. `docket model-defaults show` prints the same choices.

## Evidence

- **Before:** no model defaults page or command; each launcher picked its own model.
- **After:** store and catalog tests (`a_limited_build_skips_unlisted_models_in_dispatch_order`, `a_missing_choice_prefers_the_starting_model_without_overwriting_it`, `automatic_chat_uses_the_default_for_each_chat_kind`, `chat_and_coordinator_choices_never_offer_build_only_harnesses`, `stale_editor_cannot_clobber_another_editor`, …), editor tests (`failed_save_keeps_edits_and_allows_one_retry`, `discard_is_the_way_back_from_a_failed_save_without_writing`, …), CLI tests (`agent_set_is_refused_without_writing_any_settings`, `an_ineligible_role_refuses_the_entire_set`, …), and Projects input tests for the entry (`model_defaults_opens_from_the_entry_above_the_projects_filter`, `tab_and_enter_open_model_defaults_without_selecting_a_project`). Captures from the real window in a private headless Sway with made-up projects; the failed states used a read-only scratch settings folder. Seven afters match the picked mockups pixel for pixel; the entry matches apart from the real rows' text. `scripts/gate.sh` passed at the pinned head.

Captured: ba5498a30834db773d2bd0acc1049355d15c9e12 419c072f0e2678851212de6044e5deee006618fd

New sessions start on these defaults only after skills sk-04s.15 reads `docket model-defaults show --json` (`next.*.model.id`).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A new page, menu row and command; nothing reads the defaults until skills switches. Writes are whole-record and refuse a stale editor. The store lives under docket's data folder at `settings/model-defaults/choices.json`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
