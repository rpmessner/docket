//! Project settings on this machine (spec: `docs/specs/project-settings.md`, decisions 1-5, 35-43, 50).
//!
//! `format` is the stored document and its template tables; `preview` splits a change into
//! stricter and looser; `flow` is the state table of changing settings; `store` is the only
//! code that reads and writes the files. No project reads these settings yet: nothing here is
//! consulted by a merge, a stage or `rules::answer`.
pub mod flow;
pub mod format;
pub mod model_defaults;
pub mod preview;
mod rebase;
pub mod store;

pub use format::{Document, Edit, Values};
pub use preview::{Direction, Line, Preview, preview};
pub use rebase::{Conflict, Keep};
pub use store::{
    Copied, Effective, Entry, Error, History, HistoryRow, LastGood, Phase, Reading, RuleCopy,
    Saved, Shown, Store, TemplateUpdate, guarded_paths,
    sync::{Choice, Disagreement, SyncStatus},
};

#[cfg(test)]
mod tests;
