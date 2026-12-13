//! Shared ticket and question domain. No terminal or window dependencies.
mod codec;
pub mod graph;
mod repository;
pub mod status;
mod ticket;

pub use codec::{ParseError, parse, print};
pub use repository::{Repository, RepositoryError, Tree};
pub use ticket::{Status, Ticket, TicketType, natural_cmp, valid_id};
