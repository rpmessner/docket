# Research: Rust state machine library versus an in-house helper

Date: 2026-12-12. Question: which crate, if any, should back docket's stateful features.
Marks: **[V]** verified today at the source (crates.io API, the published crate source, the
GitHub API, or a compile run). **[I]** inferred, not checked directly.

## Recommendation

Build a small in-house crate in the workspace (working name `docket-fsm`): one `macro_rules!`
macro, no proc-macro, no dependencies. The macro generates the enums, an exhaustive `match`-based
`step` with no wildcard arm, and the same rules as a `const TABLE` for diagrams and generic tests.

Runners-up: `state-machines` 0.36 (best library fit for the compile-time preference), then
`rust-fsm` 0.8 (closest library to "pure step, output as data").

The deciding evidence:

- No surveyed crate gives all three of: effects returned as data from a pure step, a compile error
  for an unhandled state/event pair, and a table readable at runtime. **[V]** for the nine crates
  whose source I read; **[I]** that nothing else on crates.io does.
- The in-house macro does give all three. I compiled it under docket's full lint table with zero
  warnings and four passing tests. **[V]**
- Docket's states are read from disk and its events come from the CLI or the window. The state is
  never known statically at the call site, so typestate (the main thing the compile-time libraries
  add) has nothing to check there. Every typestate crate needs a runtime-dispatch escape hatch
  for this case, and that hatch reports illegal transitions at runtime. **[V]** for
  `state-machines` and `statum`.

## Constraints confirmed in the repo

- `Cargo.toml`: `unsafe_code` and `clippy::allow_attributes` forbidden; unwrap, expect, panic,
  unreachable, indexing, `wildcard_enum_match_arm` and `as` casts denied. **[V]**
- `deny.toml`: MIT, Apache-2.0, Unicode-3.0 only; `multiple-versions = "deny"`. **[V]**
- `Cargo.lock` holds only the three workspace crates today, so every dependency is new. **[V]**

## What I compiled

A scratch workspace outside the repo with docket's lint table, `clippy.toml` and `deny.toml` copied
verbatim, cargo 1.100.1: the question lifecycle in five crates and the in-house macro. **[V]**

| Probe | Result under docket's lints |
| --- | --- |
| in-house macro | Clean. Tests pass. |
| `rust-fsm` 0.8.0 | Clean. |
| `yasm` 0.6.0 | Clean. Its macro expands `#[allow(unreachable_patterns)]` into our crate; clippy did not flag it. |
| `smlang` 0.8.0 | Clean. |
| `state-machines` 0.36.2 | Compiles. Two pedantic warnings, both on the guard signature the macro requires (`&self`, `&Ctx`). |
| `statig` 0.4.1 | Compiles. Six pedantic warnings, all on the `&Event` handler signature the macro requires. The library itself uses `unsafe` (two `transmute` calls); none is generated into our crate. |

No macro tripped a deny-level lint or `forbid(unsafe_code)`. `cargo deny check licenses` passed for
all five. `cargo deny check bans` failed on duplicate syn: `smlang` needs syn 1, `rust-fsm` and
`statig` syn 2, and current `serde_derive` 1.0.230 syn 3. A syn 1 or syn 2 crate next to serde's
derive fails `multiple-versions = "deny"` unless `deny.toml` gains a skip. **[V]** I found no
place where docket turns warnings into errors. **[V]** searched, none found.

## Candidates

Downloads are all-time / last 90 days from crates.io. "Pushed" is the GitHub last-push date. All
rows **[V]** unless marked.

| Crate | Version, date | Downloads | Repo signal | Licence | Dependencies | MSRV |
| --- | --- | --- | --- | --- | --- | --- |
| `statig` | 0.4.1, 2025-07-05 | 4.8M / 196k | 815 stars, 11 open, pushed 2025-11-29 | MIT | proc-macro; 7 crates, syn 2 | 1.66 |
| `rust-fsm` | 0.8.0, 2025-07-21 | 1.6M / 345k | 265 stars, 2 open, pushed 2025-07-21 | MIT | proc-macro; 5 crates, syn 2 | none stated |
| `smlang` | 0.8.0, 2024-08-09 | 1.3M / 341k | 244 stars, 12 open, pushed 2025-01-31 | MIT OR Apache-2.0 | proc-macro; 6 crates, syn 1 | none stated |
| `state-machines` | 0.36.2, 2026-12-09 | 24k / 9k | 138 stars, 0 open, pushed 2026-12-09 | MIT OR Apache-2.0 | proc-macro; 11 crates minimum incl. serde, syn 3 | 1.99 |
| `statum` | 0.9.0, 2026-06-09 | 42k / 5.7k | 264 stars, 5 open, pushed 2026-08-31 | MIT | proc-macro (attribute macros) | 1.93 |
| `yasm` | 0.6.0, 2026-07-17 | 27k / 15k | 3 stars, 0 open, pushed 2026-07-17 | MIT | none; `macro_rules!` | none stated (edition 2024) |
| `scxml` | 0.2.3, 2026-09-13 | 2.2k / 1k | 25 stars, "passively maintained" badge | MIT OR Apache-2.0 | compact_str, serde, thiserror, quick-xml | 1.87 |
| `finny` | 0.3.0, 2026-09-30 | 29k / 3.9k | 73 stars, 1 open | MIT OR Apache-2.0 | proc-macro; arraydeque, derive_more, heapless | none stated |
| `moku` | 0.4.0, 2026-02-14 | 2.2k / 44 | 18 stars | MIT OR Apache-2.0 | proc-macro; bitflags, log | none stated |
| `sm` | 0.9.0, 2019-11-09 | 2.0M / 59k | archived | MIT OR Apache-2.0 | proc-macro | n/a |
| `typestate` | 0.9.0-rc2, 2021-09-02 | 44k / 1.6k | archived | MIT OR Apache-2.0 | proc-macro | n/a |
| `state_machine_future` | 0.2.0, 2018-11-10 | 287k / 14k | archived | MIT/Apache-2.0 | futures | n/a |

Ruled out early: `sm`, `typestate`, `state_machine_future` are archived; `rustate` depends on the
banned `anyhow`; `hsmc` has 382 downloads; `finny` and `moku` add heavier dependencies and no
Mermaid export. **[V]**, except "no table" on `finny`, which is **[I]**.

### Features

| Crate | Hierarchy | Guards | Entry/exit | Effects as data from a pure step | Table at runtime | Diagram export |
| --- | --- | --- | --- | --- | --- | --- |
| `statig` | yes | as code in handlers | yes | no; handlers mutate shared storage | no | no |
| `rust-fsm` | no | no | no | yes, but at most one `Output` per transition | no; two `match` functions | Mermaid, only into rustdoc (`diagram` feature) |
| `smlang` | no | yes, context methods | yes | no; actions are `&mut self` context methods | no | DOT, by running the `dot` binary during macro expansion |
| `state-machines` | yes | yes, methods | yes, lifecycle hooks | no; before/after callbacks | yes, `schema()` | Mermaid and JSON from `schema()` |
| `statum` | no | n/a (typestate) | no | no | yes, `GRAPH` behind `introspection` (uses `linkme`) | from `GRAPH`, not built in **[I]** |
| `yasm` | no | no | callbacks (closures) | no | yes, `states()`, `inputs()`, `next_state()` | Mermaid and a Markdown table |
| `scxml` | yes | names only | names only | not a runtime; document model | yes, it is the data | Mermaid, DOT, SCXML, XState v5 (`xstate` feature) |
| in-house | no | yes, guard ids | no (add when needed) | yes, `&'static [Effect]` | yes, `const TABLE` | Mermaid, about 15 lines |

### Compile time versus runtime

| Crate | Checked at compile time | Left to runtime | State loaded from disk | Diagram |
| --- | --- | --- | --- | --- |
| `statig` | Handlers are ordinary `match`; with docket's wildcard lint each state must name every event. **[V]** | Which transitions exist is code, not data. | State enum is generated; restore path not checked. **[I]** | None. |
| `rust-fsm` | Undeclared names. | Unlisted pair returns `None` / `TransitionImpossibleError`; generated `match` ends in `_ => None`. **[V]** | `StateMachine::from_state`. **[V]** | Only in rustdoc. |
| `smlang` | Undeclared names; guard and action methods must exist. | Unlisted pair is a runtime `Err`. | `new_with_state`. **[I]** | Needs graphviz installed at build time. **[V]** |
| `state-machines` | Undeclared target state, ambiguous duplicate transition, and (typestate mode) calling an event the state does not accept. **[V]** by mutation | Dynamic mode: illegal event is `Err(InvalidTransition)`. Unreachable state is not reported at compile time; `schema().validate()` reports dead ends at runtime. **[V]** | `Dynamic<M>::new_init_state(ctx, state)`; serde snapshot optional. **[V]** | Yes. **[V]** |
| `statum` | Illegal transitions do not exist as methods. | `#[validators]` rebuilds a typed machine from stored data and can fail. **[V]** README | Via validators. | Via introspection feature. |
| `yasm` | Duplicate pair fails a const assertion. **[V]** source | Unlisted pair is a runtime error. | Restore from a state value. **[V]** README | Yes, but built from a `HashMap`, so line order changes run to run. **[V]** |
| in-house | Every state/event pair must be listed (transition or named refusal): a missing pair is `E0004`; an undeclared state is `E0599`; a duplicate pair is an `unreachable_patterns` warning. **[V]** by mutation | Guard outcome. Reachability is a test over `TABLE`. | `State::from_name(&str) -> Option<State>`; the enum is plain data. | Yes, declaration order. |

The tension, plainly: typestate makes illegal transitions unrepresentable only where the compiler
knows the state. A question's state comes from a file. At that boundary every typestate library
falls back to an enum and a runtime check. What docket can check at compile time is the definition
itself: that the table is total, has no duplicates and names only declared things. A total `match`
checks exactly that, and no library surveyed enforces totality.

## Sketches: the question lifecycle

Rules from `docs/specs/docket.md`. Creation is the initial transition, so six events remain.

### `state-machines` (compiled)

```rust
state_machine! {
    name: Question, context: Actor, dynamic: true, initial: Open,
    states: [Open, SetAside, NeedsEvidence, Answered, Withdrawn],
    events {
        answer        { guards: [by_owner], transition: { from: [Open, SetAside], to: Answered } }
        not_now       { guards: [by_owner], transition: { from: Open, to: SetAside } }
        ask_evidence  { guards: [by_owner], transition: { from: [Open, SetAside], to: NeedsEvidence } }
        add_evidence  { transition: { from: NeedsEvidence, to: Open } }
        change_answer { guards: [by_owner], transition: { from: Answered, to: Open } }
        withdraw      { transition: { from: [Open, SetAside, NeedsEvidence], to: Withdrawn } }
    }
}
impl<S> Question<S> { fn by_owner(&self, ctx: &Actor) -> bool { ctx.is_owner } }
let mut q = DynamicQuestion::new_init_state(actor, QuestionState::Withdrawn); // from disk
q.handle(QuestionEvent::Answer); // Err(InvalidTransition { from: "Withdrawn", event: "answer" })
Question::<Open>::schema().to_mermaid();
```

Reads well. "A withdrawn question cannot be answered" is stated only by absence. Effects would
be `after:` callbacks with side effects, which breaks the pure-step rule.

### `rust-fsm` (compiled)

```rust
state_machine! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub question(Open)
    Open => { Answer => Answered [RecordAndNotify], NotNow => SetAside,
              AskEvidence => NeedsEvidence [NotifyAsker], Withdraw => Withdrawn [AppendHistory] },
    SetAside => { /* Answer, AskEvidence, Withdraw as above */ },
    NeedsEvidence => { AddEvidence => Open [AppendHistory], Withdraw => Withdrawn [AppendHistory] },
    Answered(ChangeAnswer) => Open [ReopenAndNotify],
}
// question::Impl::transition(&state, &input) -> Option<State>; ::output(..) -> Option<Output>
```

Pure and small. No guards, so "only the owner answers" lives outside the machine. One output
per transition, so effect lists become combined names such as `RecordAndNotify`.

### In-house, runtime table (the original brief)

```rust
pub const TABLE: &[Row] = &[ // Row { from, event, to, guard: Option<Guard>, effects: &'static [Effect] }
    Row { from: Open, event: Answer, to: Answered, guard: Some(ByOwner), effects: &[RecordAnswer, NotifyAsker] },
];
pub fn step(s: State, e: Event, holds: impl Fn(Guard) -> bool) -> Result<Step, Refusal> {
    let row = TABLE.iter().find(|r| r.from == s && r.event == e).ok_or(Refusal::NoRule)?;
    if let Some(g) = row.guard { if !holds(g) { return Err(Refusal::Guard(g)); } }
    Ok(Step { to: row.to, effects: row.effects })
}
```

A missing pair is a runtime `NoRule`; the compile-time preference rules this variant out.

### In-house, compile-time macro (compiled, lint-clean, tested)

```rust
machine! {
    initial Open;
    states   { Open, SetAside, NeedsEvidence, Answered, Withdrawn }
    events   { Answer, NotNow, AskEvidence, AddEvidence, ChangeAnswer, Withdraw }
    guards   { ByOwner }
    effects  { RecordAnswer, AppendHistory, NotifyAsker }
    refusals { WithdrawnIsFinal, AlreadyAnswered, NotWaitingOnOwner, NoEvidenceRequested, NoAnswerToChange }
    transitions {
        Open | SetAside + Answer [ByOwner] => Answered / [RecordAnswer, AppendHistory, NotifyAsker];
        Open + NotNow [ByOwner] => SetAside;
        NeedsEvidence + AddEvidence => Open / [AppendHistory]; // AskEvidence, ChangeAnswer elided
        Open | SetAside | NeedsEvidence + Withdraw => Withdrawn / [AppendHistory];
    }
    refuse {
        Withdrawn + Answer => WithdrawnIsFinal;   // the spec rule, stated as data
        // ...16 more lines; all 30 pairs must appear or the crate does not compile
    }
}
```

The core of the macro body:

```rust
pub const TABLE: &[Row<State, Event, Guard, Effect, Refused>] = &[
    $(Row { from: &[$(State::$from),+], event: Event::$ev, to: Some(State::$to),
            guard: __opt!($(Guard::$guard)?), effects: &[$($(Effect::$fx),*)?], refused: None },)+
    $(Row { from: &[$(State::$rfrom),+], event: Event::$rev, to: None,
            guard: None, effects: &[], refused: Some(Refused::$why) },)*
];
pub fn step(state: State, event: Event, holds: impl Fn(Guard) -> bool)
    -> Result<Step<State, Effect>, Refusal<Guard, Refused>> {
    match (state, event) {            // no wildcard arm: rustc proves totality
        $(($(State::$from)|+, Event::$ev) => {
            $(if !holds(Guard::$guard) { return Err(Refusal::Guard(Guard::$guard)); })?
            Ok(Step { to: State::$to, effects: &[$($(Effect::$fx),*)?] })
        })+
        $(($(State::$rfrom)|+, Event::$rev) => Err(Refusal::Rule(Refused::$why)),)*
    }
}
```

The whole helper (types, enum generator, macro, Mermaid renderer) is about 130 lines. A generic
test walks `TABLE`, asserts `step` agrees with every row and that pairs equal states times events.
`mermaid()` emits `Open --> Answered: Answer [ByOwner] / RecordAnswer, AppendHistory, NotifyAsker`. **[V]**

## Trade-offs of the recommendation

- Cost: docket owns about 130 lines of `macro_rules!`. Errors inside macro expansions are harder
  to read than proc-macro diagnostics, though the three I provoked pointed at the right pair or name.
- Listing every refused pair is verbose (17 lines for this machine). That is the price of totality,
  and it turns each refusal into a named, testable reason.
- No hierarchy, no entry/exit actions, one guard per pair. The ticket and question machines do not
  need them. The window and a drag-and-drop board may. **[I]**
- `step` and `TABLE` are two expansions of one declaration; the generic test keeps them in agreement.
- Add `unreachable_patterns = "deny"` to the lint table so a duplicate pair is an error.
- Later XState or SCXML export: write it from `TABLE`, or map `TABLE` into the `scxml` crate's
  model behind a dev-only tool. `scxml` exports Mermaid, DOT, SCXML and XState v5. **[V]** README;
  the mapping itself is **[I]**.

## What would change this

- A machine that needs real statechart semantics: nested states with inherited transitions,
  parallel regions, history. Then use `state-machines`, and accept callbacks collecting effects into
  the context. Do not grow the macro into a statechart engine.
- `state-machines` reaching 1.0 or slowing down. It has 29 releases in 14 months, calls itself a
  learning-focused port, and its minimal build still pulls serde. **[V]** Today that churn is the
  main reason not to build on it.
- The macro passing roughly 300 lines, or a flow built wholly in code where typestate would help.

## Sources

crates.io API records for every crate named; published crate source read locally for `statig`,
`rust-fsm`, `smlang`, `yasm`, `scxml`, `state-machines`, `statum`, `moku`, `finny` and `sm` (with
their macro crates); GitHub API repository records for each. Not checked: issue contents,
changelogs, and anything about `typestate` beyond its archive status.
