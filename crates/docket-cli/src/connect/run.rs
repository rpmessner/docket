//! Run state changes. Slot and repository effects happen outside this table.
use docket_wire::connect::RunState;
use serde::{Deserialize, Serialize};

docket_fsm::machine! {
    states { Offered, Working, Waiting, Stopping, Finished }
    events { Progress, Ask, AnswerDelivered, Stop, Finish, Abort, EndDisconnected, RefuseStart, RefuseAnswer, RefuseStop }
    effects { Claim, RecordStage, FileAsk, ClearAsk, SendStop, Settle, DropDelivery }
    refusals { OutOfDate }
    transitions {
        Offered + Progress => Working / [Claim, RecordStage];
        Working + Progress => Working / [RecordStage];
        Working + Ask => Waiting / [FileAsk];
        Waiting + AnswerDelivered => Working / [ClearAsk];
        Offered | Working | Waiting + Stop => Stopping / [SendStop];
        Working | Waiting | Stopping + Finish => Finished / [Settle];
        Offered | Working | Waiting | Stopping + Abort => Finished / [Settle];
        Offered | Working | Waiting | Stopping + EndDisconnected => Finished / [Settle];
        Offered + RefuseStart => Finished / [Settle, DropDelivery];
        Working + RefuseStart => Working / [DropDelivery];
        Waiting + RefuseStart => Waiting / [DropDelivery];
        Waiting + RefuseAnswer => Waiting / [];
        Stopping + RefuseStart => Stopping / [DropDelivery];
        Stopping + RefuseStop => Stopping / [DropDelivery];
    }
    refuse {
        Waiting | Stopping | Finished + Progress => OutOfDate;
        Offered | Waiting | Stopping | Finished + Ask => OutOfDate;
        Offered | Working | Stopping | Finished + AnswerDelivered => OutOfDate;
        Stopping | Finished + Stop => OutOfDate;
        Offered | Finished + Finish => OutOfDate;
        Finished + Abort => OutOfDate;
        Finished + EndDisconnected => OutOfDate;
        Finished + RefuseStart => OutOfDate;
        Offered | Working | Stopping | Finished + RefuseAnswer => OutOfDate;
        Offered | Working | Waiting | Finished + RefuseStop => OutOfDate;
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
