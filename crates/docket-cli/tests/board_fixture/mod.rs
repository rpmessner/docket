#![cfg(test)]

use docket_core::{
    Repository,
    column::{Actor, Change, Event, Move, Run},
};
use std::path::Path;

// Owner scheduling and worker transitions come from the window or Connect;
// use the saved move interface when the test is about a different CLI command.
pub(crate) fn move_card(root: &Path, id: &str, actor: Actor, cause: Event, run: Run) -> Move {
    let repo = Repository::load(root).expect("load board fixture");
    let last = repo.get(id).expect("fixture ticket").column_move();
    Repository::move_column(
        root,
        id,
        last,
        Change {
            actor,
            cause,
            run,
            public_reason: None,
            at: jiff::Timestamp::now(),
        },
    )
    .unwrap_or_else(|error| panic!("move {id} via {cause:?}: {error}"))
}
