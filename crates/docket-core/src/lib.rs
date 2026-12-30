//! Shared ticket and question domain. No terminal or window dependencies.
pub mod ages;
pub mod ask;
pub mod backlog;
pub mod board_evidence;
pub mod capacity;
pub mod check;
pub mod checkins;
mod codec;
pub mod column;
mod config;
pub mod consumer_contract;
pub mod coordinator;
pub mod design_review;
mod digest;
pub mod doc;
pub mod evidence;
pub mod factory;
pub mod first;
pub mod foreman;
pub mod forge;
pub mod graph;
pub mod herdr;
pub mod instruction;
pub mod issue_chat;
pub mod jev;
mod layout;
pub mod onboarding;
pub mod owner_ops;
pub mod owner_request;
pub mod pause;
pub mod pickup;
pub mod project_type;
pub mod provenance;
pub mod pull;
pub mod question;
mod repository;
pub mod rules;
pub mod settings;
pub use settings::model_defaults;
pub mod slots;
pub mod stalled;
pub mod status;
pub mod store_paths;
mod ticket;
pub mod ticket_pictures;
pub mod ticket_state;
pub mod triage;
pub mod updater;
pub mod updater_schedule;
pub mod work_approval;

pub use codec::{ParseError, parse, print};
pub use config::link::{CodeLink, LinkError};
pub use config::{BranchPolicy, RecordsMerge};
pub use provenance::{Provenance, SourceKind};
pub use repository::{
    EpicParkPreview, EpicRestore, EpicRestoreReceipt, FirstReceipt, GoReceipt, ParkedEpic,
    PauseBuilds, PauseImpact, PauseReceipt, Repository, RepositoryError, Tree, Triage,
    TriageReceipt, WindowTriageUndo, Withdrawal,
};
pub use repository::{ForeignBlocker, message, steps};
pub use ticket::{
    Approval, Decision, Role, StartedBy, Status, Ticket, TicketType, natural_cmp, valid_id,
};
