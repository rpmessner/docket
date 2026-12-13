//! One flat state machine per module. Execution and export share a declaration.

/// Every state/event pair must appear exactly once.
///
/// ```compile_fail,E0004
/// docket_fsm::machine! {
///     states { A, B } events { Go } effects {} refusals {}
///     transitions { A + Go => B; } refuse {}
/// }
/// ```
/// ```compile_fail,E0080
/// docket_fsm::machine! {
///     states { A } events { Go } effects {} refusals { Never }
///     transitions { A + Go => A; } refuse { A + Go => Never; }
/// }
/// ```
#[macro_export]
macro_rules! machine {
    (
        states { $($state:ident),+ $(,)? }
        events { $($event:ident),+ $(,)? }
        effects { $($effect:ident),* $(,)? }
        refusals { $($reason:ident),* $(,)? }
        transitions { $( $($from:ident)|+ + $ev:ident => $to:ident $(/ [$($fx:ident),*])?; )+ }
        refuse { $( $($src:ident)|+ + $denied:ident => $why:ident; )* }
    ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum State { $($state),+ }
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Event { $($event),+ }
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Effect { $($effect),* }
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Refused { $($reason),* }
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct Step { pub to: State, pub effects: &'static [Effect] }
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct Row {
            pub from: &'static [State],
            pub event: Event,
            pub result: Result<Step, Refused>,
        }
        pub const TABLE: &[Row] = &[
            $(Row { from: &[$(State::$from),+], event: Event::$ev,
                result: Ok(Step { to: State::$to, effects: &[$($(Effect::$fx),*)?] }) },)+
            $(Row { from: &[$(State::$src),+], event: Event::$denied,
                result: Err(Refused::$why) },)*
        ];
        // Exhaustiveness proves coverage. Any extra pair is therefore a duplicate.
        const _: () = {
            let pairs = [$( $((State::$from, Event::$ev),)+ )+
                         $( $((State::$src, Event::$denied),)+ )*];
            assert!(pairs.len() == [$(State::$state),+].len()
                .saturating_mul([$(Event::$event),+].len()), "wrong number of state/event pairs");
        };
        /// # Errors
        /// Returns the declared reason for a refused pair.
        pub const fn step(state: State, event: Event) -> Result<Step, Refused> {
            match (state, event) {
                $(($(State::$from)|+, Event::$ev) => Ok(Step {
                    to: State::$to, effects: &[$($(Effect::$fx),*)?],
                }),)+
                $(($(State::$src)|+, Event::$denied) => Err(Refused::$why),)*
            }
        }
        #[must_use]
        pub fn mermaid() -> String {
            let mut diagram = String::from("stateDiagram-v2\n");
            for row in TABLE {
                let next = match row.result {
                    Ok(next) => next,
                    Err(_) => continue,
                };
                for from in row.from {
                    diagram.push_str(&format!("    {from:?} --> {:?}: {:?}", next.to, row.event));
                    for (i, effect) in next.effects.iter().enumerate() {
                        diagram.push_str(if i == 0 { " / " } else { ", " });
                        diagram.push_str(&format!("{effect:?}"));
                    }
                    diagram.push('\n');
                }
            }
            diagram
        }
    };
}
