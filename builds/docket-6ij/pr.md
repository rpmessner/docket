## Summary

Tickets: docket-6ij
Design: None: nothing a user sees changes.

`[docs] allow` in `docket.toml` is already the per-project list of paths where files named like documents are fine, for example test fixtures. This change stops that list from switching the rule off wholesale.

```diff
 docs.allow pattern
+  refused if its first segment is empty or a wildcard ("**", "*", "**/*", "**/*.md", "**/fixtures/**", "")
+  refused if it matches a document location (root README/AGENTS/CLAUDE/CHANGELOG, docs/, tickets/,
+    questions/, handoffs/, notes/, builds/<id>/, builds/<id>/evidence/)
+  error names the pattern: docs.allow pattern "docs/**" covers document path docs/a.md; list fixture directories instead
```

`docket.toml` is still read from the working tree. This check catches misplaced files; it isn't a trust boundary.

## Evidence

- **Before:** `allow = ["**"]` passed with `valid: true`.
- **New tests** (`documents.rs`, 24 pass):
  - `listed_fixture_paths_pass_and_the_same_file_elsewhere_fails`;
  - `no_allow_setting_rejects_fixture_documents`;
  - `allow_refuses_whole_repo_patterns_and_names_them`;
  - `allow_refuses_patterns_covering_document_directories`.
- **Existing projects:** `docket check` with this build still passes on dotfiles, skills, form-engine and we_go_next_dev, using their current `docs.allow` lists. That includes dotfiles' `docs/sessions/archive/*.md`, because it matches no document location.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** docket check

A project whose `docs.allow` uses a leading wildcard or covers a document location now fails `check`, with the pattern named. None of the configured projects do.

Skills can list `evals/**/fixtures/**` in its own `docket.toml` for its fixtures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
