//! The foreman connection: one UTF-8 JSON value per line, independently of the window protocol.
//!
//! Use `docket connect --schema` to get both directions under `properties.from_foreman`
//! and `properties.from_docket`. The root groups them; it is not a message.
//!
//! Send `hello` first, listing all durably known run IDs. Do not launch from the
//! reply: only `start` offers work. Docket replays unacknowledged frames after
//! `hello`, including a pending `start`. Persist received effects before `ack`.
//!
//! Use a sender-unique ID across reconnects for every data frame. An `ack`
//! echoes that ID. Neither `ack` nor `hello` is itself acknowledged. A `refusal`
//! echoes the rejected ID, or `null` for a connection or framing error. Retry
//! only `unavailable`, with the same ID. A new request uses a new ID.
//!
//! An `ask` ID identifies one question within a run, independent of the frame
//! ID. A merge `answer` names the commit from its ask. `out_of_date` means the
//! head moved: ask for the new full head with a new ask ID. Merge only with an
//! `approved` answer for the exact head you pass to the forge. For `answered`,
//! `text` is free text and `option` is a single choice or picture pick.
//! `withdrawn` means no option was picked. A run leaves waiting when foreman
//! acknowledges the answer.
use schemars::{JsonSchema, Schema, schema_for};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromForeman {
    Hello {
        version: u32,
        runs: Vec<String>,
    },
    Ack {
        id: String,
    },
    Progress {
        id: String,
        run: String,
        stage: Vec<String>,
        note: String,
    },
    Ask {
        id: String,
        run: String,
        ask: String,
        #[serde(flatten)]
        request: Request,
    },
    Finish {
        id: String,
        run: String,
        outcome: FinishOutcome,
        summary: String,
        commit: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "content", rename_all = "snake_case")]
pub enum Request {
    Question(Question),
    Pictures(Pictures),
    Merge(Merge),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Question {
    pub title: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Pictures {
    #[serde(flatten)]
    pub question: Question,
    pub design_options: BTreeMap<String, BTreeMap<String, Picture>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Picture {
    pub after: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Merge {
    pub pull: String,
    pub commit: String,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FinishOutcome {
    Merged,
    Done,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromDocket {
    Hello {
        version: u32,
        runs: Vec<OpenRun>,
    },
    Ack {
        id: String,
    },
    Refusal {
        id: Option<String>,
        code: RefusalCode,
        message: String,
    },
    Start {
        id: String,
        run: String,
        ticket: String,
        title: String,
        body: String,
        project: String,
        checkout: PathBuf,
        base_commit: String,
    },
    Answer {
        id: String,
        run: String,
        ask: String,
        outcome: AnswerOutcome,
        text: Option<String>,
        option: Option<String>,
        commit: Option<String>,
    },
    Stop {
        id: String,
        run: String,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OpenRun {
    pub run: String,
    pub ticket: String,
    pub state: RunState,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Offered,
    Working,
    Waiting,
    Stopping,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnswerOutcome {
    Answered,
    Approved,
    Withdrawn,
    OutOfDate,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefusalCode {
    UnknownRun,
    NotAllowed,
    OutOfDate,
    Invalid,
    Unavailable,
}

#[derive(JsonSchema)]
#[schemars(rename = "Docket connection")]
struct Contract {
    #[schemars(rename = "version", extend("const" = VERSION))]
    _version: u32,
    #[schemars(rename = "from_foreman")]
    _from_foreman: FromForeman,
    #[schemars(rename = "from_docket")]
    _from_docket: FromDocket,
}

/// The root groups the two directional schemas; the group itself is not a frame.
#[must_use]
pub fn schema() -> Schema {
    schema_for!(Contract)
}
