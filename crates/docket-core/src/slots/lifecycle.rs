//! One job's slot lifecycle, row for row from the spec's table
//! (docs/specs/build-slots.md, "A job's slot lifecycle").
//!
//! A ticket has at most one job on this machine at a time. `Done` is final: a
//! later round on the same ticket is a new job that starts `NotStartable`. Whether
//! a waiting job is finishing work is its `JobKind`, not a separate state.
//! Pairs the spec does not list are refusals that leave the job where it is.

docket_fsm::machine! {
    states { NotStartable, Waiting, Granted, Launching, Starting, Running, Stopped, Paused, Done }
    events {
        // Go, ready, not held, not owner-waiting, unparked. A stopped new
        // start or design round also needs no terminal and no report.
        BecomesStartable,
        // The coordinator asks for a fix round, resume, step-up or the build after a pick.
        FinishingAsked,
        // The coordinator takes back a finishing ask that has not started.
        Withdrawn,
        // The rank puts the job into a free slot.
        Ranked,
        // The rank offers a slot but admission blocks this job.
        CollisionBlocked,
        // The rank offers a slot with a checked reservation.
        Admitted,
        // A matching launcher rechecks a grant, before starting its turn.
        Redeemed,
        SelfRedeemed,
        // An unused grant no longer matches the scope or admission inputs.
        Invalidated,
        // The launcher proves there was no start and none can still occur.
        LaunchFailed,
        // A terminal appeared without redeeming an enforced grant.
        UnredeemedWorking,
        UnredeemedIdle,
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
        // A stop hold is in effect and the build has no live work.
        OwnerPaused,
        // Reported, in review with nothing asked, or closed.
        Finished,
        // Another job needs a slot.
        SlotNeeded,
    }
    effects {
        LogStartable, LogWaiting, LogGranted, Notify, LogLeft, LogStarted, LogUngranted,
        Warn, LogLapsed, PauseProject, LogFreed, LogIdleStart, LogContinued, Rerank,
        ReserveClaim, KeepClaim, ReleaseReservation, LogRedeemed, LogRevoked, LogLaunchFailed,
        LogWithdrawn,
        LogOwnerPaused,
    }
    refusals {
        OneGrantPerJob, NoPreemption, NeedsAsk, AlreadyQueued, NotWaiting, NotQueued,
        NotGranted, NotRunning, NotStopped, NotLaunch, AlreadyRunning, HoldsNoSlot, Ended,
    }
    transitions {
        NotStartable | Stopped + BecomesStartable => Waiting / [LogStartable, LogWaiting];
        NotStartable | Stopped | Paused + FinishingAsked => Waiting / [LogStartable, LogWaiting];
        NotStartable | Waiting + Withdrawn => Stopped / [LogWithdrawn];
        Granted + Withdrawn => Stopped / [LogWithdrawn, ReleaseReservation, Rerank];
        Waiting + Ranked => Granted / [LogGranted, Notify];
        Waiting + CollisionBlocked => Waiting;
        Waiting + Admitted => Granted / [LogGranted, ReserveClaim, Notify];
        Granted + Redeemed => Launching / [LogRedeemed];
        Granted + SelfRedeemed => Running / [LogStarted, KeepClaim];
        Granted + Invalidated => Waiting / [LogRevoked, ReleaseReservation, Rerank];
        Launching + LaunchFailed => Waiting / [LogLaunchFailed, ReleaseReservation, Rerank];
        Granted + UnredeemedWorking => Running / [LogStarted, LogUngranted, Warn, KeepClaim];
        Granted + UnredeemedIdle => Starting / [LogIdleStart, LogUngranted, Warn, KeepClaim];
        Launching + TurnWorking => Running / [LogStarted, KeepClaim];
        Launching + StartSeenIdle => Starting / [LogIdleStart, KeepClaim];
        Launching + StartSeenStopped => Stopped / [LogStarted, LogFreed, KeepClaim, Rerank];
        Waiting + Left => NotStartable / [LogLeft];
        Granted + TurnWorking => Running / [LogStarted];
        Granted + StartSeenIdle => Starting / [LogIdleStart, KeepClaim];
        Starting + LaunchTurnWorking => Running / [LogContinued];
        Starting + Freed => Stopped / [LogFreed, Rerank];
        Starting + TurnWorking => Running / [LogFreed, LogStarted, LogUngranted, Warn];
        Granted + StartSeenStopped => Stopped / [LogStarted, LogFreed, KeepClaim, Rerank];
        Granted + Lapsed => Waiting / [LogLapsed, PauseProject, ReleaseReservation];
        Granted + Left => NotStartable / [LogLeft, ReleaseReservation, Rerank];
        Running + Freed => Stopped / [LogFreed, Rerank];
        NotStartable | Stopped + OwnerPaused => Paused / [LogOwnerPaused];
        Stopped | Paused + Finished => Done;
        Stopped + LaunchTurnWorking => Running / [LogContinued];
        NotStartable | Waiting | Stopped | Paused + TurnWorking => Running / [LogStarted, LogUngranted, Warn];
    }
    refuse {
        Stopped + Withdrawn => NotQueued;
        Launching | Starting | Running + Withdrawn => NoPreemption;
        Done + Withdrawn => Ended;
        Paused + Withdrawn => NotQueued;
        Paused + BecomesStartable => NeedsAsk;
        Paused + Ranked => NotWaiting;
        Paused + CollisionBlocked => NotWaiting;
        Paused + Admitted => NotWaiting;
        Paused + Redeemed => NotGranted;
        Paused + SelfRedeemed => NotGranted;
        Paused + Invalidated => NotGranted;
        Paused + LaunchFailed => NotLaunch;
        Paused + UnredeemedWorking => NotGranted;
        Paused + UnredeemedIdle => NotGranted;
        Paused + Left => NotQueued;
        Paused + StartSeenIdle => NotGranted;
        Paused + StartSeenStopped => NotGranted;
        Paused + LaunchTurnWorking => NotLaunch;
        Paused + Lapsed => NotGranted;
        Paused + Freed => NotRunning;
        Paused + OwnerPaused => AlreadyQueued;
        Paused + SlotNeeded => HoldsNoSlot;
        Granted + Ranked => OneGrantPerJob;
        Launching + Ranked => NoPreemption;
        NotStartable | Stopped + Admitted => NotWaiting;
        Granted + Admitted => OneGrantPerJob;
        Launching | Starting | Running + Admitted => NoPreemption;
        NotStartable | Granted | Launching | Starting | Running | Stopped + CollisionBlocked => NotWaiting;
        NotStartable | Waiting | Launching | Starting | Running | Stopped + Redeemed => NotGranted;
        NotStartable | Waiting | Launching | Starting | Running | Stopped + SelfRedeemed => NotGranted;
        NotStartable | Waiting | Launching | Starting | Running | Stopped + Invalidated => NotGranted;
        NotStartable | Waiting | Granted | Starting | Running | Stopped + LaunchFailed => NotLaunch;
        NotStartable | Waiting | Launching | Starting | Running | Stopped + UnredeemedWorking => NotGranted;
        NotStartable | Waiting | Launching | Starting | Running | Stopped + UnredeemedIdle => NotGranted;
        Launching + Left => NoPreemption;
        Launching + SlotNeeded => NoPreemption;
        Launching + BecomesStartable => AlreadyQueued;
        Launching + FinishingAsked => AlreadyQueued;
        Launching + Lapsed => NotGranted;
        Launching + Freed => NotRunning;
        Launching + Finished => NotStopped;
        Launching + LaunchTurnWorking => NotLaunch;
        Done + CollisionBlocked => Ended;
        Done + Admitted => Ended;
        Done + Redeemed => Ended;
        Done + SelfRedeemed => Ended;
        Done + Invalidated => Ended;
        Done + LaunchFailed => Ended;
        Done + UnredeemedWorking => Ended;
        Done + UnredeemedIdle => Ended;
        Starting | Running + Ranked => NoPreemption;
        Starting | Running + SlotNeeded => NoPreemption;
        // Pairs the spec leaves unlisted.
        Granted + SlotNeeded => NoPreemption;
        Starting | Running + Left => NoPreemption;
        Waiting | Granted | Starting | Running + BecomesStartable => AlreadyQueued;
        Waiting | Granted | Starting | Running + FinishingAsked => AlreadyQueued;
        NotStartable | Stopped + Ranked => NotWaiting;
        NotStartable | Stopped + Left => NotQueued;
        NotStartable | Waiting | Starting | Running | Stopped + Lapsed => NotGranted;
        NotStartable | Waiting | Granted | Stopped + Freed => NotRunning;
        Waiting | Granted | Launching | Starting | Running + OwnerPaused => NoPreemption;
        Done + OwnerPaused => Ended;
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
