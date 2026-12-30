//! Historical owner-request record, decoded only to read the old approval store.
use crate::Ticket;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub id: String,
    pub quote: String,
    pub terminal: String,
    pub at: String,
}

impl Ticket {
    #[must_use]
    pub fn owner_request(&self) -> Option<&Request> {
        self.own_go()?.request.as_ref()
    }
}
