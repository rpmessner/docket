use super::{Epic, Repository, State};
use crate::{Decision, TicketType};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpicGroup {
    Active,
    CrossBlocked,
    Idle,
    Finished,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Summary {
    pub group: EpicGroup,
    pub closed: usize,
    pub total: usize,
    pub ready: usize,
    pub go: usize,
}

fn group(done: bool, building: bool, ready: usize, go: usize, outside: bool) -> EpicGroup {
    if done {
        EpicGroup::Finished
    } else if building || ready > 0 || go > 0 {
        EpicGroup::Active
    } else if outside {
        EpicGroup::CrossBlocked
    } else {
        EpicGroup::Idle
    }
}

fn outside(repo: &Repository, epic: Option<&str>, ticket: &crate::Ticket) -> bool {
    ticket.blocked_by.iter().any(|id| {
        repo.get(id).is_some_and(|t| {
            t.parent
                .as_deref()
                .is_some_and(|parent| Some(parent) != epic)
                || (t.ticket_type == TicketType::Epic
                    && Some(t.id.as_str()) != epic
                    && t.parent.is_none())
        }) && !repo.blocker_closed(ticket, id)
    })
}

impl Epic<'_> {
    #[must_use]
    pub fn summary(&self, repo: &Repository) -> Summary {
        Summary::of(
            repo,
            Some(self.id),
            &self.nodes.iter().map(|n| (n.ticket, n.state)),
        )
    }
}

impl Summary {
    pub(super) fn of<'a>(
        repo: &Repository,
        epic: Option<&str>,
        children: &(impl ExactSizeIterator<Item = (&'a crate::Ticket, State)> + Clone),
    ) -> Self {
        let total = children.len();
        let count = |state| children.clone().filter(|(_, s)| *s == state).count();
        let closed = count(State::Closed);
        let ready = count(State::Ready);
        let remaining = || children.clone().filter(|(_, s)| *s != State::Closed);
        let go = remaining()
            .filter(|(t, _)| matches!(t.decision(), Decision::Go(_)))
            .count();
        let outside = remaining().any(|(t, _)| outside(repo, epic, t));
        Self {
            group: group(
                closed == total,
                count(State::Building) > 0,
                ready,
                go,
                outside,
            ),
            closed,
            total,
            ready,
            go,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EpicGroup, group};

    #[test]
    fn epic_group_precedence() {
        for (done, building, ready, go, outside, expected) in [
            (true, false, 0, 0, false, EpicGroup::Finished),
            (false, true, 0, 0, true, EpicGroup::Active),
            (false, false, 1, 0, true, EpicGroup::Active),
            (false, false, 0, 1, true, EpicGroup::Active),
            (false, false, 0, 0, true, EpicGroup::CrossBlocked),
            (false, false, 0, 0, false, EpicGroup::Idle),
        ] {
            assert_eq!(group(done, building, ready, go, outside), expected);
        }
    }
}
