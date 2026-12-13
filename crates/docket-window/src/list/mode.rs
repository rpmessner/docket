use docket_core::graph::State as Column;

docket_fsm::machine! {
    states { Open, All, BlockedOpen, BlockedAll }
    events { Done, Blocked, Clear }
    effects {} refusals {}
    transitions {
        Open | BlockedOpen | BlockedAll + Done => All;
        All + Done => Open;
        Open + Blocked => BlockedOpen;
        All + Blocked => BlockedAll;
        BlockedOpen + Blocked => Open;
        BlockedAll + Blocked => All;
        Open | All | BlockedOpen | BlockedAll + Clear => Open;
    }
    refuse {}
}
impl State {
    pub(crate) fn visible(self, column: Column) -> bool {
        match self {
            Self::All => true,
            Self::Open => column != Column::Closed,
            Self::BlockedOpen | Self::BlockedAll => column == Column::Blocked,
        }
    }
}
