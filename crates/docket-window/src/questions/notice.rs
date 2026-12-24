use docket_core::owner_ops::QuestionNotice;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AnswerDelivery {
    Failed,
    Resending,
    FailedAgain,
}

/// Whether a failed send may still have arrived, and whether the owner has let it go.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Doubt {
    #[default]
    Settled,
    Timed,
    Dismissed,
}

#[derive(Clone)]
pub(super) struct Notice {
    pub(super) job: QuestionNotice,
    pub(super) target: String,
    pub(super) revision: usize,
    pub(super) result: Option<Result<(), String>>,
    pub(super) doubt: Doubt,
    state: State,
}

docket_fsm::machine! {
    states { Sending, Delivered, Failed, Resending, FailedAgain }
    events { Sent, NotDelivered, Resend }
    effects { Send }
    refusals { Unavailable }
    transitions {
        Sending | Resending + Sent => Delivered;
        Sending + NotDelivered => Failed;
        Resending + NotDelivered => FailedAgain;
        Failed | FailedAgain + Resend => Resending / [Send];
    }
    refuse {
        Delivered | Failed | FailedAgain + Sent => Unavailable;
        Delivered | Failed | FailedAgain + NotDelivered => Unavailable;
        Sending | Delivered | Resending + Resend => Unavailable;
    }
}

impl Notice {
    pub(super) fn new(job: QuestionNotice) -> Self {
        Self {
            revision: job.revision,
            job,
            target: String::new(),
            result: None,
            doubt: Doubt::Settled,
            state: State::Sending,
        }
    }

    pub(super) fn handoff(&self) -> Option<AnswerDelivery> {
        match self.state {
            State::Sending | State::Delivered => None,
            State::Failed => Some(AnswerDelivery::Failed),
            State::Resending => Some(AnswerDelivery::Resending),
            State::FailedAgain => Some(AnswerDelivery::FailedAgain),
        }
    }

    pub(super) fn resend(&mut self) -> bool {
        let Ok(next) = step(self.state, Event::Resend) else {
            return false;
        };
        self.state = next.to;
        self.result = None;
        self.doubt = Doubt::Settled;
        next.effects.contains(&Effect::Send)
    }

    pub(super) fn settle(&mut self, result: Result<(), String>) {
        let event = if result.is_ok() {
            Event::Sent
        } else {
            Event::NotDelivered
        };
        if let Ok(next) = step(self.state, event) {
            self.state = next.to;
            self.result = Some(result);
        }
    }
}
