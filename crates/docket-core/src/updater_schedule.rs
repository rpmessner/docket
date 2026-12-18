//! Schedule registration, triggers, and receipt-check policy for the local updater.
//! Triggers never execute commands or URLs from a receipt, and unknown receipt formats
//! stop activation rather than falling through to the local installer.
docket_fsm::machine! {
    states { Unscheduled, Scheduled, Reading, Offline, Incompatible }
    events {
        Register, Login, Wake, Reconnect, Timer, TokenChanged, Revoke,
        Unreachable, Malformed, Replayed, Incompatible, Current, Newer
    }
    effects {
        InstallJob, WithdrawJob, ResetWorker, ReadReceipt,
        KeepCurrent, ReportIncompatible, HandOff
    }
    refusals { Unexpected }
    transitions {
        Unscheduled + Register => Scheduled / [InstallJob, ResetWorker];
        Scheduled + Register => Scheduled / [InstallJob];
        Offline + Register => Offline / [InstallJob];
        Incompatible + Register => Incompatible / [InstallJob];
        Scheduled | Offline | Incompatible + Login => Reading / [ReadReceipt];
        Scheduled | Offline | Incompatible + Wake => Reading / [ReadReceipt];
        Scheduled | Offline | Incompatible + Reconnect => Reading / [ReadReceipt];
        Scheduled | Offline | Incompatible + Timer => Reading / [ReadReceipt];
        Scheduled | Reading | Offline | Incompatible + TokenChanged => Scheduled / [InstallJob, ResetWorker];
        Unscheduled | Scheduled | Reading | Offline | Incompatible + Revoke => Unscheduled / [WithdrawJob];
        Reading + Unreachable => Offline / [KeepCurrent];
        Reading + Malformed => Scheduled / [KeepCurrent];
        Reading + Replayed => Scheduled / [KeepCurrent];
        Reading + Incompatible => Incompatible / [ReportIncompatible];
        Reading + Current => Scheduled / [HandOff];
        Reading + Newer => Scheduled / [HandOff];
    }
    refuse {
        Reading + Register => Unexpected;
        Unscheduled | Reading + Login => Unexpected;
        Unscheduled | Reading + Wake => Unexpected;
        Unscheduled | Reading + Reconnect => Unexpected;
        Unscheduled | Reading + Timer => Unexpected;
        Unscheduled + TokenChanged => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Unreachable => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Malformed => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Replayed => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Incompatible => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Current => Unexpected;
        Unscheduled | Scheduled | Offline | Incompatible + Newer => Unexpected;
    }
}
