#[cfg(test)]
mod tests {
    use docket_core::pickup::{Pickup, classify};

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
}
