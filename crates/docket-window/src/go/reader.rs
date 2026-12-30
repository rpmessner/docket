use docket_core::{Approval, Decision, Ticket};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Approve,
    Separate,
    Remove,
    Move,
}

pub(super) fn choices(ticket: &Ticket) -> &'static [Choice] {
    use Choice::{Approve, Move, Remove, Separate};
    match ticket.decision() {
        Decision::Go(Approval::Own { .. }) => &[Remove, Move],
        Decision::Go(Approval::Inherited { .. }) => &[Separate, Move],
        Decision::Go(Approval::Settings { .. }) | Decision::Undecided => &[Approve, Move],
        Decision::Backlog { .. } => &[Approve],
    }
}

#[cfg(test)]
impl crate::Shell {
    #[cfg(test)]
    pub(crate) fn fixture_error(&mut self, id: &str) {
        self.go.reader_feedback = Some(id.into());
        self.go.error = Some(
            "Approval not saved. The ticket changed on disk. Check the ticket and try again."
                .into(),
        );
    }
}
