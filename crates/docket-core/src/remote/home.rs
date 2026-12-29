//! Read-only Home projection, in the publishing machine's order. Project keys are opaque.
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeRequest {
    pub v: u8,
    pub read: String,
    pub project: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HomeSnapshot {
    pub v: u8,
    pub store: String,
    pub project: Option<String>,
    pub scope: String,
    pub problems: Vec<String>,
    pub order_pending: bool,
    pub building: Vec<HomeCard>,
    pub finishing: Vec<HomeCard>,
    pub start_order: Vec<HomeCard>,
    pub stuck: Vec<HomeCard>,
    pub blocked_count: usize,
    pub blocked: Vec<HomeCause>,
    pub work: Vec<HomeWork>,
    pub landed: [Vec<String>; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeCard {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub rank: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeCause {
    pub title: String,
    pub waiting: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeWork {
    pub project: String,
    pub epics: Vec<HomeEpic>,
    pub standalone: Vec<HomeCard>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeEpic {
    pub title: String,
    pub closed: usize,
    pub total: usize,
    pub activity: String,
}
