//! Recording-side serialization of the two consents and terminal outcomes.
docket_fsm::machine! {
    states { Idle, Offered, Revealed, Compare, ApprovingConfirmed, RecordingConfirmed, Commit, Committed, Aborted, Revoked }
    events { Offer, Reveal, Possess, ApprovingConsent, RecordingConsent, Published, Abort, Revoke }
    effects { Reserve, OpenTranscript, ShowCode, KeepApprovingConsent, KeepRecordingConsent, Pin, ReleaseDecision, Discard, Retire }
    refusals { Inactive }
    transitions {
        Idle + Offer => Offered / [Reserve];
        Offered + Reveal => Revealed / [OpenTranscript];
        Revealed + Possess => Compare / [ShowCode];
        Compare + ApprovingConsent => ApprovingConfirmed / [KeepApprovingConsent];
        Compare + RecordingConsent => RecordingConfirmed / [KeepRecordingConsent];
        ApprovingConfirmed + RecordingConsent => Commit / [KeepRecordingConsent, Pin];
        RecordingConfirmed + ApprovingConsent => Commit / [KeepApprovingConsent, Pin];
        Commit + Published => Committed / [ReleaseDecision];
        Offered | Revealed | Compare | ApprovingConfirmed | RecordingConfirmed | Commit + Abort => Aborted / [Discard];
        Committed + Revoke => Revoked / [Retire];
    }
    refuse {
        Offered | Revealed | Compare | ApprovingConfirmed | RecordingConfirmed | Commit | Committed | Aborted | Revoked + Offer => Inactive;
        Idle | Revealed | Compare | ApprovingConfirmed | RecordingConfirmed | Commit | Committed | Aborted | Revoked + Reveal => Inactive;
        Idle | Offered | Compare | ApprovingConfirmed | RecordingConfirmed | Commit | Committed | Aborted | Revoked + Possess => Inactive;
        Idle | Offered | Revealed | ApprovingConfirmed | Commit | Committed | Aborted | Revoked + ApprovingConsent => Inactive;
        Idle | Offered | Revealed | RecordingConfirmed | Commit | Committed | Aborted | Revoked + RecordingConsent => Inactive;
        Idle | Offered | Revealed | Compare | ApprovingConfirmed | RecordingConfirmed | Committed | Aborted | Revoked + Published => Inactive;
        Idle | Committed | Aborted | Revoked + Abort => Inactive;
        Idle | Offered | Revealed | Compare | ApprovingConfirmed | RecordingConfirmed | Commit | Aborted | Revoked + Revoke => Inactive;
    }
}
