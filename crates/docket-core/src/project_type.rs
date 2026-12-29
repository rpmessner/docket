//! A project's merge type: what the owner's settings say, which types the factory defines,
//! and the owner-only change. The verdict itself stays in `pull`.
pub use crate::config::type_setting::{ALWAYS, Current, current, key, set, types};
pub use crate::pull::merge_types::MergeType;
