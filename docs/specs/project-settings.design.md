# Design pack: project settings

[Spec](project-settings.md) · docket-d6j · Drawn at docket `d44c6720`, skills `cc2ed24e`, dotfiles `7ee771e`, foreman `2c7ab1e`

**Legend:** + green = added, ~ amber = changed, − red = removed. Unmarked parts exist today. File names for new records are placeholders; the spec leaves them to the builder.

## Data

No database. These are files.

### Now

```mermaid
erDiagram
  PROJECTS_TOML ||--o{ PROJECT_ENTRY : "lists"
  PROJECTS_LOCAL ||--o{ PROJECT_ENTRY : "overrides by key"
  PROJECT_ENTRY }o--|| MERGE_TYPE : "type names it"
  PROJECT_ENTRY {
    string key
    string path
    string prefix
    string type "missing means production"
    list protected_paths
  }
  MERGE_TYPE {
    string key "production, personal, prototyping"
    bool owner_approve
    bool review
    string gate "full or builds-and-tests, changes nothing"
  }
  DOCKET_TOML {
    string work_branch
    list release_branches
    bool records_merge
    list advisory_checks
  }
  CLOSEOUT_TOML {
    string install "one command, no project has it"
  }
  LOOP_RECORD {
    string stage_log "written by agents"
    string gates "commands as the brief gave them"
  }
```

From: docket `crates/docket-core/src/config.rs` (`Registration`, `registry`, `read_project_merge_settings`), `crates/docket-core/src/pull/merge_types.rs` (`factory_types`, `FactoryPolicy::load`), skills `factory/factory.yaml` (`merge-types`), skills `closeout.py` (install), and the accepted research on docket-d6j.1.

### Proposed

```mermaid
erDiagram
  TEMPLATE ||--o{ PROJECT_SETTINGS : "+ starts"
  DEFAULTS ||--o{ PROJECT_SETTINGS : "+ notices, cleanup, words only"
  PROJECT_SETTINGS ||--o{ SETTINGS_VERSION : "+ every save"
  PROJECT_SETTINGS ||--o| MACHINE_EXCEPTIONS : "+ per machine"
  PROJECT_SETTINGS ||--o{ CHECK : "+"
  PROJECT_SETTINGS ||--o{ CUSTOM_STEP : "+"
  PROJECT_SETTINGS ||--o{ RELEASE_TARGET : "+"
  RELEASE_TARGET ||--o{ RELEASE_RECORD : "+"
  BUILD ||--|| RULE_COPY : "+ saved at start"
  SETTINGS_VERSION ||--o{ RULE_COPY : "+ copied from"
  TICKET ||--o| TICKET_RULES : "+ stricter by anyone, looser by owner"
  PULL_REQUEST ||--o{ CHECK_OVERRIDE : "+ owner, one check, one commit"
  TEMPLATE {
    string key "+ production, personal, prototyping"
    int version "+"
  }
  DEFAULTS {
    string new_project_template "+"
    map notices "+"
    map cleanup_days "+"
    list private_words "+ never shown in a project"
  }
  PROJECT_SETTINGS {
    string project "+"
    string template "+"
    int template_version "+ moves only after a preview"
    map changed "+ only what differs from the template"
    list protected_folders "~ from projects.toml"
  }
  SETTINGS_VERSION {
    int version "+"
    string at "+"
    string by "+ owner"
    string why "+ optional"
  }
  CHECK {
    string name "+"
    string command "+"
    list when_files "+ empty means always"
    string level "+ must pass or warn only"
    string machine "+ optional"
  }
  CUSTOM_STEP {
    string name "+"
    string point "+ before the pull request or after the merge"
    string command "+"
    int limit_seconds "+"
  }
  RELEASE_TARGET {
    string name "+"
    string follows "+ optional target"
    string release "+ script or host"
    string check "+"
    string undo "+ or cannot be undone"
    bool asks "+"
    string machine "+ runs it and keeps the record"
    bool required "+ ticket waits for it"
  }
  RELEASE_RECORD {
    string version "+ commit or number"
    string result "+"
    string reported_at "+ by the target"
  }
  RULE_COPY {
    string ticket "+"
    string settings_version "+"
    map rules "+"
  }
  CHECK_OVERRIDE {
    string check "+"
    string head "+"
    string reason "+"
  }
```

| Record | Kept in | Who writes | Change | Can be undone | Moving over |
| --- | --- | --- | --- | --- | --- |
| Project settings, defaults, versions | private settings repository; on this machine only until it exists | owner, through docket | + | yes, History | from `type` and `protected_paths`; before and after shown |
| Local exceptions | this machine | owner, through docket | + | yes | from `projects.local.toml` paths |
| Rule copy | this machine, guarded | docket, at build start | + | n/a, removed with the build | running builds get today's rules at the switch; keeps the ticket's own answers too |
| Ticket rules | stricter: the ticket; looser: an owner record | anyone; owner | + | yes | none |
| Check override | owner record beside approvals | owner | + | expires with the commit | none |
| Release record | the machine the target belongs to, guarded | docket | + | n/a | none |
| `projects.toml` `type` | as today | nobody after the switch | − once every project has switched | yes | read until then |
| `docket.toml` branch keys | as today | pull request | ~ read-only on screen, then a warning only (decision 31) | yes | with part three |
| Verdict | `docket pull show --json` | docket | + one reason, + why | yes | the guard learns it first |

## State

### Now: the type button

```mermaid
stateDiagram-v2
  [*] --> Closed
  Closed --> Choosing: Toggle
  Choosing --> Closed: Toggle
  Confirming --> Closed: Toggle
  Choosing --> Saving: PickSafe
  Choosing --> Confirming: PickLoosening
  Confirming --> Saving: Confirm
  Confirming --> Choosing: Cancel
  Saving --> Closed: Saved
  Saving --> Choosing: Failed
```

From: the `docket_fsm::machine!` table in docket `crates/docket-window/src/view/picker/project_type.rs`. The spec removes this control.

### Proposed: + changing a project's settings

```mermaid
stateDiagram-v2
  classDef added fill:#d4f7d4,stroke:#2a8a2a,color:#111
  s0: Viewing
  s1: Can't be read, last good copy shown
  s2: Unsaved changes
  s3: Preview
  [*] --> s0
  s0 --> s1: settings can't be read
  s0 --> s2: you change a setting
  s1 --> s0: settings can be read again
  s2 --> s0: you discard
  s2 --> s1: settings can't be read
  s2 --> s3: you press Preview and save
  s1 --> s2: settings can be read again
  s3 --> s0: you save
  s3 --> s1: settings can't be read
  s3 --> s2: you keep editing or saving fails, edits kept
  class s0,s1,s2,s3 added
```

Checked with TLC: 250 states, no rule broken.

| Rule checked | Result |
| --- | --- |
| A save writes exactly what the last preview showed, even if another machine saved in between | holds |
| Nothing can be saved while settings can't be read | holds |
| Edits are lost only by discarding or saving them | holds |

Not drawn: a save that finds newer settings stays in Preview with a new preview.

### Now: releases

No release machine exists. After a merge, dispatch can run one install command, and nothing records what is live (docket-d6j.1, docket-d6j.2).

### Proposed: + one release target

Drawn for a target that asks first. A target that doesn't ask goes straight from "Newer version waiting" to "Releasing".

```mermaid
stateDiagram-v2
  classDef added fill:#d4f7d4,stroke:#2a8a2a,color:#111
  s0: Up to date
  s1: Newer version waiting
  s2: Asking you
  s3: Releasing
  s4: Checking
  s5: Stopped, you are told
  s6: Undoing
  s7: Paused after undo
  s8: Waiting for a fix
  [*] --> s0
  s0 --> s1: a change merges
  s1 --> s2: docket asks you
  s2 --> s3: you approve that version
  s3 --> s4: target reports the version
  s3 --> s5: the step fails or times out
  s4 --> s0: the check passes
  s4 --> s5: the check fails
  s5 --> s3: you release again
  s5 --> s6: you press Undo
  s4 --> s1: the check passes
  s0 --> s6: you press Undo
  s6 --> s7: last good version is back
  s6 --> s5: undo fails
  s1 --> s6: you press Undo
  s7 --> s8: you resume releases
  s7 --> s3: you release again
  s2 --> s6: you press Undo
  s8 --> s3: you release again
  s8 --> s1: a change merges
  s7 --> s1: you resume releases
  s8 --> s6: you press Undo
  class s0,s1,s2,s3,s4,s5,s6,s7,s8 added
```

Checked with TLC for targets that ask (282 states) and that don't (396 states), no rule broken.

| Rule checked | Result |
| --- | --- |
| A target that asks never releases a version you didn't approve | holds |
| Nothing releases by itself while paused | holds |
| Nothing starts during a hold | holds |
| Undo is always possible from Stopped, hold or not | holds |
| Outside a release, what is live is the last good version | holds |
| Only undo goes to an older version | holds |
| The version you undid goes out again only when you release it | holds |

The last rule came from drawing this chart: without it, resuming releases would have put the bad version straight back. It is now in decision 25.

Not modelled: several targets following each other, a second Undo reaching further back than one good version, and what the host itself does. Not drawn: turning a hold on or off, and a newer change arriving while docket is asking.

**Formal check: recommended.** Property: a target that asks never runs a version the owner didn't approve, and an undone version never returns by itself.

Models: `~/.cache/owner-chat/settings-model/`. To run one again: `~/.agents/skills/statechart/scripts/statechart Target.tla --config Target_TRUE.cfg --view release.view.ts --out <new folder>`; the settings one uses `Save.tla`, `Save.cfg` and `save.view.ts`.

## Flows

### Saving a change

```mermaid
sequenceDiagram
  actor You
  participant W as Settings screen
  participant D as Docket rules
  participant S as Settings repository
  You->>W: change Approve from Always to Only for risky
  Note over W: Settings: you change a setting
  W->>D: what would happen to the sample tickets
  D-->>W: "What will happen" updates
  You->>W: Preview and save
  W->>S: read the stored version
  W->>D: compare, open pull requests, running builds
  D-->>W: looser, so only later builds
  You->>W: Save
  alt stored version unchanged
    W->>S: write a new version, then sync
    S-->>W: saved, or saved here only
  else changed on another machine
    W-->>You: a new preview, nothing saved
  end
```

### A build under settings, to a merge without Approve

```mermaid
sequenceDiagram
  participant C as Coordinator
  participant D as Docket rules
  participant B as Build
  participant P as Pull request
  participant G as Merge guard
  C->>D: start a build for the ticket
  D->>D: save the rule copy (guarded)
  D-->>C: which stages apply, and why
  C->>B: build
  B-->>C: report
  C->>C: skipped stages logged as skipped by settings
  C->>D: may the pull request open at this commit
  alt a must-pass check failed or did not run
    D-->>C: no, and which check
  else all passed
    C->>P: open
  end
  C->>D: may it merge
  D->>D: fetch settings once, then the stricter of copy and current
  alt risky, or docket can't tell
    D-->>C: waits for your Approve, and why
  else allowed by settings
    D-->>G: allowed, at this exact commit
    G->>P: merge that commit
  end
```

Failure path: no rule copy, or settings that can't be read with no last good copy, both end at "waits for your Approve".

### A bad release, then undo

```mermaid
sequenceDiagram
  actor You
  participant D as Docket
  participant T as Target
  D->>T: release step (Target: Releasing)
  T-->>D: reports the new version (Target: Checking)
  D->>T: run the check
  T-->>D: fails (Target: Stopped)
  D-->>You: interrupts you, later targets don't start
  You->>D: Undo (Target: Undoing)
  D->>T: undo step
  T-->>D: reports the last good version (Target: Paused after undo)
  D->>D: file the fix ticket
  You->>D: Resume (Target: Waiting for a fix)
  Note over D: the fix merges, so releases go on
```

## UI

Mockup: `~/.cache/owner-chat/settings-mockups/index.html`, layout D, picked in docket-q-375584c9ba986faf. It uses docket's live theme, font and control sizes, with made-up projects. The other three layouts are in the same page for comparison.

Changed since the pick, to match later answers:
- "Defaults for all projects" shows only the starting template, notices, cleanup and private words.
- "Never" reads "Never, except one-way changes and protected folders".
- Merge shows where work lands, read-only for now. Install is a step after the merge instead of a switch.
- Try it is on in every template, because it runs in every project today.
- The cleanup setting is about leftover work folders.
- The header says who runs the project's builds.

| Screen | States pictured |
| --- | --- |
| Project settings | everyday, unsaved, preview, history, new project, can't be read, loading, wide and narrow |
| Defaults for all projects | everyday |
| Projects menu | Settings button, a project whose settings can't be read |

The words for each state are in the spec, decision 53.

Critique (hierarchy, composition, typography, color, density, affordance, and heuristics for the save flow), run on the rendered pages. Fixed: misaligned text in menus, steps that didn't fit on one screen, bright unticked boxes, a header that wrapped in a narrow window, and lost space under a chosen step.

Left for the build's design round:
- On a short window the examples start below the fold; the first should stay visible while a setting changes.
- Forms for adding a check, a step and a target are not drawn. Nor are "Changed elsewhere", "Saved, not synced", the moving-over preview, the ticket's own stricter or looser rules, or the override. Each needs a picture before it is built.
- Light theme is not pictured.
