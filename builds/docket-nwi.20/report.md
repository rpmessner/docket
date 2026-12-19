# docket-nwi.20 report: Jev scores at Go for opted-in projects

Branch `feat/docket-nwi.20-jev-scores`, base `5cf1ebd3`, passing HEAD `499dea8593624997bd6ab0238f181e4898e304b0`. Complete, not partial. Nothing pushed.

## What changed

- **Core `docket_core::jev`** (`crates/docket-core/src/jev.rs`, `jev/wire.rs`)
  - Records live in `<git common dir>/docket/jev/<id>` as JSON, one per ticket: `{"score": {at, jev_model, body_hash, model_pick, model_confidence, size_pick, size_confidence} | null, "override": {size, model, reason, by, at} | null}`.
    - This is the ticket's `JevScore` with its fields nested under `score`, because an override can exist without any score.
    - `clean_closed` and `clean_go` never touch this folder, so records are kept after close.
    - `docket/jev` is added to `store_paths::GIT_ONLY`, so `guard paths` now lists it and edit-tool writes to it are guarded.
  - One `Scorer` trait. `Fake` is for tests and counts calls. `Jev` is the hosted scorer.
  - `refresh(root, settings, scorer)` scores every due ticket of the main checkout: open (not started), Go (own or inherited), not an epic, and with no score for the current text.
    - One request per ticket. A pass stops at the first failure.
    - "Text" is the title, a blank line and the body; `body_hash` is its SHA-256.
    - A per-repo lock (`jev/.lock`) means two processes never score the same text twice.
  - `size(record)` and `JevScore::size()`/`model()`: an override wins, then a pick with confidence ≥ 0.55, else medium on the default builder (`None`). `size()` is the input for nwi.9's Size tier.
  - `set_override(root, id, Some|None)` keeps the score. Clearing the only content deletes the file.
  - Pinned model: `MODEL = "jev-1.16.0"`.
    - The request asks for that model.
    - A reply that names any other model is rejected.
    - The record stores the model the reply named, which always equals the pin.
  - Wire format follows nwi.2: one `POST https://api.typesafe.ai/v1/systemone` with `{model, state, questions: {model: choice haiku|sonnet|opus, size: choice small|medium|large}}`, with described criteria. Both instructions mark the ticket as untrusted data. Replies are validated strictly: known labels only, confidence in [0, 1].
- **Platform `docket_platform::https::post_json`**: one HTTPS POST through the system `curl`, the same way docket already uses `git`, `gh` and `hc`, so no new crates.
  - The key and body go to curl on stdin (`-q --config -`), never in argv; `-q` ignores `~/.curlrc`.
  - The request is limited to `proto =https` and `max-redirs 0`.
  - The deadline is 5 s in total: curl's `max-time 5`, plus docket kills curl at 5 s. There are no retries.
  - Keys with spaces or control characters are refused.
- **Triggers.** Scoring runs after the action, and its result never fails Go.
  - CLI: after a successful `go` (not `--clear`/`--migrate`), `update`, `new`, `triage`, `check`, and `remote act` (after the reply is written).
  - `docket check` catches hand edits to a ticket body, since agents run it after every edit.
  - Window: after Go from the reader, the Go panel, the graph batch and Backlog triage, on a background thread.
  - Only `docket_window::run_on` enables the window hook, so in-process window tests never read settings or reach the network.
  - `capacity` and every other read never score.
- **`docket score <id>`** (new command):
  - Without options it shows the record and the size and model ranking uses.
  - `--size`/`--model` with `--reason` sets an override. `by` is `HC_TERMINAL_ID`, required like `hold`.
  - `--clear` removes the override.
  - Help, catalog and `skill.txt` are updated.
- **`docket capacity --json`** has a new `scores` map: the stored records of open tickets with their effective `size` and `model`. It is omitted when empty, so existing output is unchanged.
- `slots::Size` gains serde (lowercase) and `as_str`. `jev::Model::as_str`.

## Machine settings (for the owner's key step)

In `~/.config/docket/config.toml` (`$XDG_CONFIG_HOME/docket/config.toml`):

```toml
[jev]
projects = ["docket", "sk", "dot"]   # ticket prefixes allowed to send ticket text; one entry per project
key_file = "<path to your TypeSafe key file>"  # a file containing only the key; ~ is expanded
```

- Keys are `jev.projects` (a list of ticket prefixes, compared with each repo's prefix) and `jev.key_file` (a path).
- Unknown keys under `[jev]` are refused. A refused file means nothing is sent.
- The owner opts in by prefix. The prefixes come from each repo's `docket.toml`: `docket` for docket, `sk` for skills, `dot` for dotfiles.
- With no `[jev]` table, an empty `projects` list, no `key_file`, or a missing or empty key file, docket sends nothing and every ticket ranks medium.
- The key is never printed, logged or stored. Nothing tracked names a key path.
- **First opt-in scores the backlog:** the next trigger in an opted-in repo scores every already-approved open ticket, one request each. That is about 0.2 s per ticket when Jev is up.

## Evidence

- Core acceptance tests, `crates/docket-core/tests/jev.rs`, all with the fake scorer (11 tests):
  - A project not opted in sends nothing and ranks medium. So does a missing key, a missing key file or an empty one.
  - One request at Go and none on an unchanged repeat. A body edit rescores once. After `in_progress`, nothing is sent.
  - The pinned ID is in every record. Confidence 0.5 ranks medium.
  - An override with a reason wins and survives a rescore. Clearing it restores the score. An override works with no Jev score at all.
  - Jev down: Go stays and the ticket ranks medium, and a pass stops at the first failure.
  - Records outlive `clean_closed`.
  - An epic's Go scores its children, not the epic.
- Mutation check: I made five deliberate breaks to the code (status filter removed, stop-on-failure removed, key check dropped, override not kept, threshold dropped). Each one failed exactly one test.
- CLI end-to-end, `crates/docket-cli/tests/jev.rs`: the real binary, sandboxed, with a recording `curl` on PATH. No TypeSafe call.
  - `go` makes one request. `check` and `capacity --json` send nothing. `capacity` shows `scores.test-1.size = large`.
  - `update --body` makes one more request. After `in_progress`, nothing is sent.
  - The key is absent from curl's argv, the stored record and `docket score` output. It appears only in curl's stdin config.
  - With no opt-in, another project, no key file or a missing key file, there are zero calls.
  - With curl sleeping 30 s, `go` returns in about 5 s, Go is saved, and there is no score.
  - An override needs a reason, wins, records `by = t9`, and `--clear` restores the score.
  - When I removed `update` from the trigger list, the CLI test failed.
- Platform unit tests: the config travels on stdin and argv is exactly `-q --config -`; escaping is right; a slow child times out at the deadline; a failed request is an error; unsafe keys and non-https URLs are refused.
- A probe against real curl 8.23 checked the config escaping. A local HTTP server received `{"state":"a \"q\" \\n é"}` with `Authorization: Bearer abc`.
- Final gate passed at `499dea85`, run from the main checkout under the shared lock (output below).

## Review (against 5cf1ebd3)

### Standards
- Fixed:
  - Clippy disallows `serde_json::Value/Map`, `Cell`, `fs::write` and `Result::ok`. I replaced them with typed structs, `&mut self` scorers and `File::create` writes.
  - Doc backticks.
  - A function in `go.rs` went over the 100-line limit; the hook moved into a helper.
- Minor, open:
  - Core's hosted `Jev` scorer reaches the network through `docket_platform`, as core already does through `gh` in forge.rs. Core gains no new crate dependency.
  - `Settings::parse` reads the key file, so parsing does I/O. That keeps the "no key" decision in one place.

### Spec (ticket Details and Acceptance)
- All four Acceptance checks are covered by tests (above). Each record has the pinned model, confidence, time and body hash, and is kept after close. An override carries value, reason, by and at.
- **Deviation:** the `JevScore` fields sit under `score`, beside `override`, not flat (reason above).
- **Not wired yet:** nwi.9's rank is not called by any command yet. `jev::size(load(root).get(id))` is the input for `slots::inputs::job(.., size, ..)` when the capacity rank lands. Ranking can only use stored records: there is no scorer on any read path.
- "Again if the body changes before start" happens at the next trigger after the edit: `update`, or `check` for a hand edit. A hand edit with no later docket command stays unscored until one runs.

### Risk (persistence, wire, public API, shared config, concurrency)
- Persistence: a new store folder `docket/jev`, protected like the others: the guard inventory is updated, and the agent-user setup already owns all of `.git/docket`. Temp files and `.lock` start with a dot and are skipped on load.
- Wire: `capacity --json` gains an optional `scores` field. Additive.
- Shared config: a new `[jev]` table. Other readers of `config.toml` do not deny unknown top-level keys (checked: coordinator `Config`, capacity `Settings`). `[builds]` keeps `deny_unknown_fields` and is unchanged.
- Concurrency and latency: a scoring pass holds the per-repo lock while requests run. A second process waits up to 7 s for the lock, then skips.
  - **Worst case for a CLI Go in a contended moment:** about 12 s (7 s lock wait plus a 5 s request).
  - When Jev is down, each trigger with a due ticket costs one 5 s attempt.
  - Window Go never waits: it scores on its own thread.
  - `remote act` replies first, but the process exits only after scoring.
- Agent-user builds cannot read the owner's key or write `.git/docket`, so they send nothing and fail silently. That is expected.

## Not verified
- **No live TypeSafe call** (owner's step after install). Response parsing follows the SDK 0.6.0 type declarations (`{model, answers: {name: {type, choice, confidence, probabilities}}, usage}`). The real reply is unseen.
- **Window hooks were not run end to end.** I opened a scratch window (workspace 15, isolated XDG dirs, fake curl), but the guard refused `docket ui send go test-1` as an owner action, so I did not route around it. The window paths rest on review and the shared `after_write` that the CLI tests exercise. The scratch window is closed (`hyprctl` shows only the owner's PID 3908171); `/tmp/jevprobe` is removed.

## Remaining / discovered work
- Wire `jev::size` into the capacity rank when the D1 rank reaches `docket capacity` (the nwi slice that ranks on read).
- Owner step: create the key file under `~/.ssh` and add the `[jev]` table above.
- README: no change per ticket. At epic close, document the `[jev]` settings in the config example.

## Commits
- `eace2274` feat: Jev scores beside Go marks behind one scorer seam
- `dd4d679a` feat: score after CLI Go and edits; docket score; capacity scores
- `4d77702c` feat: score after Go in the window
- `f6fa6424` fix: clearing the only override leaves no empty record
- `5674bfb8` style: backtick TypeSafe in test docs
- `499dea85` fix: capacity reads scores with let-else

## Final gate

Command list, run from `~/dev/utils/docket`:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.20 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output:

```
check_gate docket-nwi.20: ok
gates feat/docket-nwi.20-jev-scores: ok
```

`builds/docket-nwi.20/gates.json`: tip `499dea8593624997bd6ab0238f181e4898e304b0`, exit 0. The earlier `gate-fail-1.log` was two doc-backtick warnings, fixed in `5674bfb8`.

## Try it
Not user-facing (Visual change: No). No preview or walkthrough. The owner's live check after install:
1. Add `[jev]`.
2. Approve a ticket in an opted-in repo.
3. Run `docket score <id>`. Expect a line starting `Jev jev-1.16.0 at …`, and the ticket under `scores` in `docket capacity --json`.
