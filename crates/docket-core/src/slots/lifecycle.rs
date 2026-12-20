//! One job's slot lifecycle, row for row from the spec's table
//! (docs/specs/build-slots.md, "A job's slot lifecycle").
//!
//! A ticket has at most one job on this machine at a time. `Done` is final: a
//! later round on the same ticket is a new job that starts `NotStartable`. Whether
//! a waiting job is finishing work is its `JobKind`, not a separate state.
//! Pairs the spec does not list are refusals that leave the job where it is.

docket_fsm::machine! {
    states { NotStartable, Waiting, Granted, Starting, Running, Stopped, Done }
    events {
        // Go, ready, not held, not owner-waiting, unparked.
        BecomesStartable,
        // The coordinator asks for a fix round, resume, step-up or the build after a pick.
        FinishingAsked,
        // The rank puts the job into a free slot.
        Ranked,
        // Blocked, held, Go removed or parked.
        Left,
        // The Herdr snapshot shows the job's turn working.
        TurnWorking,
        // A grant's new build is first seen idle on turn zero.
        StartSeenIdle,
        // A grant's start is observed with a stopped turn.
        StartSeenStopped,
        // A new launch first seen idle now works its first turn.
        LaunchTurnWorking,
        // Ten minutes pass with the grant unused.
        Lapsed,
        // Turn ended, blocked, errored, or quota-, harness- or auth-stalled.
        Freed,
        // Reported, in review with nothing asked, or closed.
        Finished,
        // Another job needs a slot.
        SlotNeeded,
    }
    effects {
        LogStartable, LogWaiting, LogGranted, Notify, LogLeft, LogStarted, LogUngranted,
        Warn, LogLapsed, PauseProject, LogFreed, LogIdleStart, LogContinued, Rerank,
    }
    refusals {
        OneGrantPerJob, NoPreemption, AlreadyQueued, NeedsAsk, NotWaiting, NotQueued,
        NotGranted, NotRunning, NotStopped, NotLaunch, AlreadyRunning, HoldsNoSlot, Ended,
    }
    transitions {
        NotStartable + BecomesStartable => Waiting / [LogStartable, LogWaiting];
        NotStartable | Stopped + FinishingAsked => Waiting / [LogStartable, LogWaiting];
        Waiting + Ranked => Granted / [LogGranted, Notify];
        Waiting + Left => NotStartable / [LogLeft];
        Granted + TurnWorking => Running / [LogStarted];
        Granted + StartSeenIdle => Starting / [LogIdleStart];
        Starting + LaunchTurnWorking => Running / [LogContinued];
        Starting + Freed => Stopped / [LogFreed, Rerank];
        Starting + TurnWorking => Running / [LogFreed, LogStarted, LogUngranted, Warn];
        Granted + StartSeenStopped => Stopped / [LogStarted, LogFreed, Rerank];
        Granted + Lapsed => Waiting / [LogLapsed, PauseProject];
        Granted + Left => NotStartable / [LogLeft, Rerank];
        Running + Freed => Stopped / [LogFreed, Rerank];
        Stopped + Finished => Done;
        Stopped + LaunchTurnWorking => Running / [LogContinued];
        NotStartable | Waiting | Stopped + TurnWorking => Running / [LogStarted, LogUngranted, Warn];
    }
    refuse {
        Granted + Ranked => OneGrantPerJob;
        Starting | Running + Ranked => NoPreemption;
        Starting | Running + SlotNeeded => NoPreemption;
        // Pairs the spec leaves unlisted.
        Granted + SlotNeeded => NoPreemption;
        Starting | Running + Left => NoPreemption;
        Waiting | Granted | Starting | Running + BecomesStartable => AlreadyQueued;
        Waiting | Granted | Starting | Running + FinishingAsked => AlreadyQueued;
        Stopped + BecomesStartable => NeedsAsk;
        NotStartable | Stopped + Ranked => NotWaiting;
        NotStartable | Stopped + Left => NotQueued;
        NotStartable | Waiting | Starting | Running | Stopped + Lapsed => NotGranted;
        NotStartable | Waiting | Granted | Stopped + Freed => NotRunning;
        NotStartable | Waiting | Granted | Starting | Running + Finished => NotStopped;
        Running + TurnWorking => AlreadyRunning;
        NotStartable | Waiting | Starting | Running | Stopped + StartSeenIdle => NotGranted;
        NotStartable | Waiting | Starting | Running | Stopped + StartSeenStopped => NotGranted;
        NotStartable | Waiting | Granted | Running + LaunchTurnWorking => NotLaunch;
        NotStartable | Waiting | Stopped + SlotNeeded => HoldsNoSlot;
        Done + BecomesStartable => Ended;
        Done + FinishingAsked => Ended;
        Done + Ranked => Ended;
        Done + Left => Ended;
        Done + TurnWorking => Ended;
        Done + StartSeenIdle => Ended;
        Done + StartSeenStopped => Ended;
        Done + LaunchTurnWorking => Ended;
        Done + Lapsed => Ended;
        Done + Freed => Ended;
        Done + Finished => Ended;
        Done + SlotNeeded => Ended;
    }
}
