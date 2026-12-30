use crate::{Shell, SlotReading, model};
use docket_core::{
    Repository, Ticket,
    pickup::Pickup,
    slots::{
        JobKind,
        reading::{Queued, Reading, UNGRANTED},
    },
};
use jiff::{Timestamp, tz::TimeZone};

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Supporting,
    Deadline,
    Warning,
    Error,
}

pub(super) struct Detail {
    pub state: Pickup,
    pub text: String,
    pub tone: Tone,
}

impl Shell {
    pub(super) fn slot_detail(&self, repo: &Repository, ticket: &Ticket) -> Option<Detail> {
        let model = self.model.as_ref()?;
        if model.parked.contains(&repo.root) || self.unreadable_record(repo, ticket).is_some() {
            return None;
        }
        let id = &ticket.id;
        let reading = match self.ranked_slots()? {
            SlotReading::Loading => return None,
            SlotReading::Paused(reason) => {
                if !model.queue.get(&repo.root)?.contains(id) {
                    return None;
                }
                let row = model.pickup(
                    &self.pulls,
                    &repo.root,
                    ticket,
                    false,
                    self.terminals.get(id),
                );
                if row.state != Pickup::Unclaimed
                    && !(row.state == Pickup::NeedsDesign
                        && matches!(
                            row.reason.as_deref(),
                            Some("missing" | "incomplete" | "not_approved")
                        ))
                {
                    return None;
                }
                return Some(Detail {
                    state: Pickup::WaitingForSlot,
                    text: format!("Slots paused: history not saved ({reason}). Try again."),
                    tone: Tone::Error,
                });
            }
            SlotReading::Ranked(reading) => reading,
        };
        if reading.ungranted.iter().any(|run| &run.ticket == id) {
            return Some(Detail {
                state: Pickup::Building,
                text: UNGRANTED.into(),
                tone: Tone::Warning,
            });
        }
        if let Some(grant) = reading.granted.iter().find(|grant| &grant.ticket == id) {
            return Some(Detail {
                state: Pickup::Granted,
                text: format!("Start by {}", clock(grant.expires)),
                tone: Tone::Deadline,
            });
        }
        let waiting = reading.waiting.iter().find(|queued| &queued.ticket == id)?;
        let text = match reading.lapsed.get(id) {
            Some(deadline) => format!(
                "Slot passed on: the coordinator didn't start it by {}",
                clock(*deadline)
            ),
            None => waiting_text(waiting, reading, model),
        };
        Some(Detail {
            state: Pickup::WaitingForSlot,
            text,
            tone: Tone::Supporting,
        })
    }
}

fn clock(at: Timestamp) -> String {
    at.to_zoned(TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}

fn job_label(job: JobKind) -> &'static str {
    match job {
        JobKind::New => "",
        JobKind::DesignRound => "Design round",
        JobKind::FixRound => "Fix round",
        JobKind::Resume => "Resume",
        JobKind::StepUp => "Step-up",
        JobKind::AfterPick => "Build after design pick",
        JobKind::SelfBuild => "Self-build",
    }
}

fn place(place: usize) -> String {
    if place == 1 {
        return "next in line".into();
    }
    let suffix = match (place.checked_rem(100), place.checked_rem(10)) {
        (Some(11..=13), _) => "th",
        (_, Some(1)) => "st",
        (_, Some(2)) => "nd",
        (_, Some(3)) => "rd",
        _ => "th",
    };
    format!("{place}{suffix} in line")
}

fn waiting_text(waiting: &Queued, reading: &Reading, model: &model::Model) -> String {
    let place = place(waiting.place);
    if waiting.job != JobKind::New {
        return format!("{} · {place}", job_label(waiting.job));
    }
    let ahead: Vec<_> = waiting
        .ahead
        .iter()
        .map(|ahead| {
            let id = &ahead.ticket;
            if ahead.job != JobKind::New {
                return format!("{id} ({})", job_label(ahead.job).to_lowercase());
            }
            if reading.guaranteed_in_line.contains(id) {
                let project = model
                    .repos
                    .iter()
                    .filter_map(model::Checkout::readable)
                    .find(|repo| repo.prefix() == Some(ahead.project.as_str()))
                    .map_or_else(|| ahead.project.clone(), |repo| model::name(&repo.root));
                return format!(
                    "{id} ({project}'{} guaranteed slot)",
                    if project.ends_with('s') { "" } else { "s" }
                );
            }
            id.clone()
        })
        .collect();
    match ahead.split_last() {
        None => place,
        Some((last, [])) => format!("{place} · behind {last}"),
        Some((last, rest)) => format!("{place} · behind {} and {last}", rest.join(", ")),
    }
}
