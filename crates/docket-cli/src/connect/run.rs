//! Run state changes. Slot and repository effects happen outside this table.
use docket_wire::connect::RunState;
use serde::{Deserialize, Serialize};

docket_fsm::machine! {
    states { Offered, Working, Waiting, Stopping, Finished }
    events { Progress, Ask, AnswerDelivered, Stop, Finish, Abort }
    effects { Claim, RecordStage, FileAsk, ClearAsk, SendStop, Settle }
    refusals { OutOfDate }
    transitions {
        Offered + Progress => Working / [Claim, RecordStage];
        Working + Progress => Working / [RecordStage];
        Working + Ask => Waiting / [FileAsk];
        Waiting + AnswerDelivered => Working / [ClearAsk];
        Offered | Working | Waiting + Stop => Stopping / [SendStop];
        Working | Waiting | Stopping + Finish => Finished / [Settle];
        Offered | Working | Waiting | Stopping + Abort => Finished / [Settle];
    }
    refuse {
        Waiting | Stopping | Finished + Progress => OutOfDate;
        Offered | Waiting | Stopping | Finished + Ask => OutOfDate;
        Offered | Working | Stopping | Finished + AnswerDelivered => OutOfDate;
        Stopping | Finished + Stop => OutOfDate;
        Offered | Finished + Finish => OutOfDate;
        Finished + Abort => OutOfDate;
    }
}

impl State {
    pub(super) const fn open(self) -> Option<RunState> {
        match self {
            Self::Offered => Some(RunState::Offered),
            Self::Working => Some(RunState::Working),
            Self::Waiting => Some(RunState::Waiting),
            Self::Stopping => Some(RunState::Stopping),
            Self::Finished => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "State", rename_all = "snake_case")]
pub(super) enum StateName {
    Offered,
    Working,
    Waiting,
    Stopping,
    Finished,
}
