#[cfg(test)]
pub(super) fn proposal() -> &'static str {
    include_str!("../../../docket-core/tests/fixtures/complete.ticket")
        .split_once("\n---\n\n")
        .expect("ticket header")
        .1
}
