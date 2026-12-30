docket_fsm::machine! {
    states { Idle, Offered }
    events { Mark, Undo }
    effects { Forget, Write, Clear }
    refusals { Expired }
    transitions {
        Idle + Mark => Offered / [Write];
        Offered + Mark => Offered / [Forget, Write];
        Offered + Undo => Idle / [Clear, Forget];
    }
    refuse { Idle + Undo => Expired; }
}
