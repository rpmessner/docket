pub(super) const EPIC: &str =
    "Search and recover archived review notes across projects, machines and all prior releases.";
pub(super) const NEW: [(&str, &str); 3] = [
    (
        "docket-dnc.37.17",
        "Restore the last search and selected result after reopening an archived discussion, even when its original project folder has moved to another machine overnight",
    ),
    (
        "docket-dnc.38.2",
        "Compare two revisions of a review note side by side",
    ),
    (
        "docket-dnc.39.8",
        "Keep the ticket number next to each search result when several projects share a name",
    ),
];
pub(super) const ASKS: [(&str, &str, &str); 4] = [
    (
        "docket-dnc.37.3",
        "3 layouts for search results",
        "View options",
    ),
    (
        "docket-dnc.38.7",
        "Should private notes appear in exports?",
        "Open question",
    ),
    (
        "docket-dnc.39.5",
        "Try restoring a deleted review on the laptop",
        "View step",
    ),
    (
        "docket-dnc.40.9",
        "Check the archive migration before merging",
        "View PR #482",
    ),
];
pub(super) const WORK: [(&str, &str, &str); 7] = [
    (
        "docket-dnc.37.2",
        "Mockups being prepared",
        "Compare the original review with the revised proposal without losing your place in a long discussion",
    ),
    (
        "docket-dnc.38.4",
        "Building",
        "Index comments from renamed projects and link back to the paragraph that matched",
    ),
    (
        "docket-dnc.39.1",
        "Held",
        "Waiting for the archive maintainer to confirm the retention policy for older review attachments",
    ),
    (
        "docket-dnc.40.5",
        "Waiting for a slot",
        "Export the full review history and preserve links to notes that have moved",
    ),
    (
        "docket-dnc.41.6",
        "Building",
        "Recover local annotations after a project folder moves to a second disk",
    ),
    (
        "docket-dnc.42.3",
        "Held",
        "Waiting for the storage team to finish copying the original attachments to the new mirror",
    ),
    (
        "docket-dnc.42.8",
        "Waiting for a slot",
        "Remember the last selected release when returning to the list of outstanding reviews",
    ),
];
pub(super) const STUCK: [(&str, &str, &str); 2] = [
    (
        "docket-dnc.40.2",
        "Restore links to archived reviews",
        "No build started. The coordinator could not be reached.",
    ),
    (
        "docket-dnc.41.4",
        "Rebuild the attachment index",
        "The build stopped before it could verify the imported files. The coordinator needs to restart it.",
    ),
];
