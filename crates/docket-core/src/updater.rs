//! Local rollout policy. The installer supplies verified observations, never commands
//! from a receipt. Open/Closed describe a verified candidate, not a launch request.
docket_fsm::machine! {
    states { NotEnrolled, Checking, Building, Waiting, Ready, Activating, Retry, Current }
    events { Consent, Poll, Match, Drift, Newer, Fork, Hook, Closed, Open, Click, Busy, Verified, Failed, Revoke }
    effects { Read, Acknowledge, Stage, Discard, WaitFork, WaitHook, Indicate, Swap, Relaunch, Verify, Record, Restore, Backoff, Cancel }
    refusals { Unexpected }
    transitions {
        NotEnrolled + Consent => Checking / [Read];
        Checking | Current | Retry | Waiting + Poll => Checking / [Read];
        Checking | Ready + Match => Current / [Discard, Acknowledge];
        Checking + Drift => Building / [Stage];
        Checking + Newer => Building / [Stage];
        Ready + Newer => Building / [Discard, Stage];
        Checking | Building | Ready + Fork => Waiting / [Discard, WaitFork];
        Checking | Building | Ready + Hook => Waiting / [Discard, WaitHook];
        Building | Ready + Closed => Activating / [Swap, Verify];
        Building + Open => Ready / [Indicate];
        Ready + Click => Activating / [Swap, Relaunch, Verify];
        Building + Newer => Checking / [Discard, Read];
        Building + Busy => Checking / [Discard, Read];
        Ready + Busy => Ready / [Indicate];
        Activating + Verified => Current / [Record];
        Checking | Building | Ready + Failed => Retry / [Discard, Backoff];
        Activating + Failed => Retry / [Restore, Backoff];
        NotEnrolled | Checking | Building | Waiting | Ready | Activating | Retry | Current + Revoke => NotEnrolled / [Cancel];
    }
    refuse {
        Checking | Building | Waiting | Ready | Activating | Retry | Current + Consent => Unexpected;
        NotEnrolled | Building | Ready | Activating + Poll => Unexpected;
        NotEnrolled | Building | Waiting | Activating | Retry | Current + Match => Unexpected;
        NotEnrolled | Building | Waiting | Ready | Activating | Retry | Current + Drift => Unexpected;
        NotEnrolled | Waiting | Activating | Retry | Current + Newer => Unexpected;
        NotEnrolled | Waiting | Activating | Retry | Current + Fork => Unexpected;
        NotEnrolled | Waiting | Activating | Retry | Current + Hook => Unexpected;
        NotEnrolled | Checking | Waiting | Activating | Retry | Current + Closed => Unexpected;
        NotEnrolled | Checking | Waiting | Ready | Activating | Retry | Current + Open => Unexpected;
        NotEnrolled | Checking | Building | Waiting | Activating | Retry | Current + Click => Unexpected;
        NotEnrolled | Checking | Waiting | Activating | Retry | Current + Busy => Unexpected;
        NotEnrolled | Checking | Building | Waiting | Ready | Retry | Current + Verified => Unexpected;
        NotEnrolled | Waiting | Retry | Current + Failed => Unexpected;
    }
}
