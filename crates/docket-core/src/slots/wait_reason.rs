//! Slot waits are recorded by the allocator; a manual card wait cannot replace them.

pub(crate) const REFUSAL: &str =
    "This is a slot wait. Keep the card scheduled; Docket shows its place in the slot line.";

/// Whether a reason describes a build-slot wait rather than a blocker.
#[must_use]
pub(crate) fn is_slot_wait(reason: &str) -> bool {
    let lowered = reason.to_lowercase();
    let words: Vec<&str> = lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let text = format!(" {} ", words.join(" "));
    if PHRASES
        .iter()
        .any(|phrase| text.contains(&format!(" {phrase}")))
    {
        return true;
    }
    words
        .windows(5)
        .any(|run| matches!(run, [n, "of", m, "in", "use"] if is_number(n) && is_number(m)))
}

/// Phrases matched at the start of a word, so "build slots" and "slot waits" count. Capacity
/// counts only as a state ("at capacity"), never as a bare noun ("capacity planning").
const PHRASES: &[&str] = &[
    "build slot",
    "slot wait",
    "build limit",
    "waiting for a slot",
    "slots in use",
    "at capacity",
    "no capacity",
    "over capacity",
    "capacity reached",
    "waiting for capacity",
    "full capacity",
];

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::is_slot_wait;

    #[test]
    fn slot_wait_reasons_are_refused() {
        for reason in [
            "waiting for a build slot (8 of 8 in use)",
            "Waiting for a slot",
            "slot wait on docket-abc",
            "slot waits behind docket-abc",
            "build slots are full",
            "build-slot wait",
            "build limit reached",
            "8 of 8 in use",
            "BUILD SLOT",
            "all slots in use",
            "at capacity",
            "over capacity, retry later",
            "no capacity for this project",
            "capacity reached",
            "waiting for capacity",
            "full capacity",
        ] {
            assert!(is_slot_wait(reason), "{reason}");
        }
    }

    #[test]
    fn bare_capacity_and_real_dependencies_still_hold() {
        for reason in [
            "",
            "Await merge",
            "Pause",
            "Revisit scope",
            "Harness choice pending",
            "Waiting on the slot allocation decision",
            "Slot machine design",
            "Build of docket-abc is green",
            "Blocked by docket-nwi.9",
            "Waiting for review of docket-abc; see docket capacity",
            "docket capacity shows the grant lapsed; waiting on the owner",
            "waiting on the capacity planning ticket docket-x",
            "Capacity planning review",
            "Waiting on the 2 of 3 checks in CI",
            "Wait for the schema to land",
        ] {
            assert!(!is_slot_wait(reason), "{reason}");
        }
    }
}
