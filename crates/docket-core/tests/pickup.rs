#[cfg(test)]
mod tests {
    use docket_core::pickup::{Pickup, classify, dispatch};

    #[test]
    fn pickup_precedence() {
        use Pickup::{Building, Held, Unclaimed, WaitingOnYou};
        for (live, wait, question, pull, expected) in [
            (true, Some("owner"), true, true, Building),
            (false, Some("other-1"), true, true, Held),
            (false, Some("owner"), false, false, WaitingOnYou),
            (false, Some(""), false, false, Held),
            (false, None, true, false, WaitingOnYou),
            (false, None, true, true, WaitingOnYou),
            (false, None, false, true, Pickup::InReview),
            (false, None, false, false, Unclaimed),
        ] {
            assert_eq!(classify(live, wait, question, pull), expected);
        }
    }

    #[test]
    fn design_wait_precedes_review() {
        use Pickup::{Held, InReview, NeedsDesign, WaitingOnYou};
        for (wait, design, ask, expected) in [
            (None, Some("pending"), false, NeedsDesign),
            (None, Some("pending"), true, NeedsDesign),
            (None, None, true, WaitingOnYou),
            (None, None, false, InReview),
            (Some("owner"), Some("pending"), false, WaitingOnYou),
            (Some("condition:auth"), Some("pending"), false, Held),
            (Some("condition:quota"), None, true, Held),
            (Some("condition:harness"), None, false, Held),
            (Some(""), Some("pending"), false, Held),
        ] {
            assert_eq!(dispatch(None, false, wait, design, ask, true), expected);
        }
    }
}
