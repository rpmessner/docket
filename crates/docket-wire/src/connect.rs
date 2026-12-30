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
//! echoes that ID. `hello`, `ack` and `refusal` have no ID of their own and
//! are not acknowledged. Docket's `refusal` echoes the rejected ID, or `null`
//! for a connection or framing error. Retry only `unavailable`, with the same
//! ID. A new request uses a new ID.
//!
//! Foreman's `refusal` names the rejected docket frame by ID or by the 1-based
//! stdout line number, counting every newline-ended line on the connection.
//! `unsupported_version` without a locator rejects docket's `hello`. Send
//! refusals only when docket's `hello` advertises version 2 or later.
//!
//! An `ask` ID identifies one question within a run, independent of the frame
//! ID. A merge `answer` names the commit from its ask. `out_of_date` means the
//! head moved: ask for the new full head with a new ask ID. Merge only with an
//! `approved` answer for the exact head you pass to the forge. For `answered`,
//! `text` is free text and `option` is a single choice or picture pick.
//! `withdrawn` means no option was picked. `unanswered` can report a question
//! set aside (no commit) or a pull sent back (`text` gives the reason and any
//! owner comment; `commit` is the rejected pin). It never grants permission to
//! merge. After a fix, use a new merge ask ID. `merged` reports a merge that already
//! happened at the approved pin; it does not authorize a merge. A run leaves
//! waiting when foreman acknowledges the answer. Use `finish` with `stopped`
//! or `failed` to decline an offer before sending progress.
mod schema;

use schema::{Describe, Node};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

pub const VERSION: u32 = 2;

macro_rules! reference {
    ($name:ident) => {
        impl Describe for $name {
            fn field() -> Node {
                Node::reference(stringify!($name))
            }
        }
    };
}

macro_rules! messages {
    ($name:ident { $( $variant:ident = $tag:literal {
        $( $(#[$attr:meta])* $field:ident : $ty:ty $(=> $default:literal)? ),+ $( ; flatten $embedded:ident : $inner:ty )?
    } ),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(tag = "type")]
        pub enum $name {
            $(#[serde(rename = $tag)]
            $variant {
                $($(#[$attr])* $field: $ty,)+
                $(#[serde(flatten)] $embedded: $inner,)?
            },)+
        }
        impl $name {
            fn definition() -> Node {
                Node::choices(vec![$({
                    let mut node = Node::object();
                    node.tag("type", $tag);
                    $(node.property(stringify!($field), <$ty>::field(), !<$ty>::OPTIONAL $(&& !$default)?);)+
                    $(node.variants(<$inner>::variants());)?
                    node
                }),+])
            }
        }
    };
}

macro_rules! records {
    ($name:ident {
        $($(#[$attr:meta])* $field:ident : $ty:ty $(=> $default:literal)?),+
        $( ; flatten $embedded:ident : $inner:ty )?
    }) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        pub struct $name {
            $(#[serde(flatten)] pub $embedded: $inner,)?
            $($(#[$attr])* pub $field: $ty,)+
        }
        reference!($name);
        impl $name {
            fn definition() -> Node {
                let mut node = Node::object();
                $(node.flatten(<$inner>::definition());)?
                $(node.property(stringify!($field), <$ty>::field(), !<$ty>::OPTIONAL $(&& !$default)?);)+
                node
            }
        }
    };
}

macro_rules! words {
    ($name:ident { $( $variant:ident = $word:literal ),+ $(,)? }) => {
        #[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $word)] $variant,)+
        }
        reference!($name);
        impl $name {
            fn definition() -> Node { Node::words(vec![$($word),+]) }
        }
    };
}

messages!(FromForeman {
    Hello = "hello" { version: u32, runs: Vec<String> },
    Ack = "ack" { id: String },
    Refusal = "refusal" { id: Option<String>, line: Option<u32>, reason: DeliveryRefusalReason },
    Progress = "progress" { id: String, run: String, stage: Vec<String>, note: String },
    Ask = "ask" { id: String, run: String, ask: String; flatten request: Request },
    Finish = "finish" {
        id: String, run: String, outcome: FinishOutcome, summary: String, commit: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        after_merge: Vec<String> => true
    },
});

macro_rules! requests {
    ($($variant:ident = $tag:literal ($inner:ty)),+ $(,)?) => {
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(tag = "kind", content = "content")]
        pub enum Request {
            $(#[serde(rename = $tag)] $variant($inner),)+
        }
        impl Request {
            fn variants() -> Vec<Node> {
                vec![$({
                    let mut node = Node::object();
                    node.tag("kind", $tag);
                    node.field::<$inner>("content");
                    node
                }),+]
            }
        }
    };
}

requests! {
    Question = "question" (Question),
    Pictures = "pictures" (Pictures),
    Merge = "merge" (Merge),
}

records!(Question {
    title: String,
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    options: Vec<String> => true,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    evidence: Vec<String> => true,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recommendation: Option<String>
});

records!(Pictures {
    design_options: BTreeMap<String, BTreeMap<String, Picture>>;
    flatten question: Question
});

records!(Picture {
    after: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    before: Option<String>
});

records!(Merge {
    pull: String,
    commit: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    checks: Vec<String> => true,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    records: bool => true
});

words!(FinishOutcome {
    Merged = "merged", Done = "done", Stopped = "stopped", Failed = "failed",
});

messages!(FromDocket {
    Hello = "hello" { version: u32, runs: Vec<OpenRun> },
    Ack = "ack" { id: String },
    Refusal = "refusal" { id: Option<String>, code: RefusalCode, message: String },
    Start = "start" { id: String, run: String, ticket: String, title: String, body: String, project: String, checkout: PathBuf, base_commit: String },
    Answer = "answer" { id: String, run: String, ask: String, outcome: AnswerOutcome, text: Option<String>, option: Option<String>, commit: Option<String> },
    Stop = "stop" { id: String, run: String, reason: String },
});

records!(OpenRun {
    run: String,
    ticket: String,
    state: RunState
});

words!(RunState {
    Offered = "offered", Working = "working", Waiting = "waiting", Stopping = "stopping",
});

words!(AnswerOutcome {
    Answered = "answered", Approved = "approved", Withdrawn = "withdrawn", OutOfDate = "out_of_date",
    Merged = "merged", Unanswered = "unanswered",
});

words!(RefusalCode {
    UnknownRun = "unknown_run", NotAllowed = "not_allowed", OutOfDate = "out_of_date",
    Invalid = "invalid", Unavailable = "unavailable",
});

words!(DeliveryRefusalReason {
    Unparseable = "unparseable", Schema = "schema", UnsupportedVersion = "unsupported_version",
});

/// The root groups the two directional schemas; the group itself is not a frame.
#[must_use]
pub fn schema() -> impl Serialize {
    Node::contract(
        VERSION,
        BTreeMap::from([
            (
                "AnswerOutcome",
                AnswerOutcome::definition().described(
                    "Only approved authorizes merging the exact commit. Unanswered includes questions set aside (no commit) and pulls sent back (reason and any owner comment in text, rejected head in commit).",
                ),
            ),
            ("DeliveryRefusalReason", DeliveryRefusalReason::definition()),
            ("FinishOutcome", FinishOutcome::definition()),
            ("FromDocket", FromDocket::definition()),
            ("FromForeman", FromForeman::definition()),
            ("Merge", Merge::definition()),
            ("OpenRun", OpenRun::definition()),
            ("Picture", Picture::definition()),
            ("Pictures", Pictures::definition()),
            ("Question", Question::definition()),
            ("RefusalCode", RefusalCode::definition()),
            ("RunState", RunState::definition()),
        ]),
    )
}
