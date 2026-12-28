use docket_core::{
    slots::{
        history::{Event, WaitLine},
        reading::Reading,
    },
    ticket_state::Slot,
};
use std::collections::{BTreeMap, BTreeSet};

/// A dry rank reports the grants it would write. They lead the line but do not
/// count as Starting until a coordinator read actually records them.
pub(super) fn project(reading: &Reading, history: &[WaitLine]) -> BTreeMap<String, Slot> {
    let new_grants: Vec<_> = reading
        .lines
        .iter()
        .filter(|line| line.event == Event::Granted)
        .collect();
    let simulated: BTreeSet<_> = new_grants.iter().map(|line| line.ticket.as_str()).collect();
    let mut slots = BTreeMap::new();
    for (place, line) in (1_usize..).zip(&new_grants) {
        slots.insert(
            line.ticket.clone(),
            Slot::Queued {
                place,
                continues: line.job.finishing(),
            },
        );
    }
    for job in &reading.waiting {
        slots.insert(
            job.ticket.clone(),
            Slot::Queued {
                place: new_grants.len().saturating_add(job.place),
                continues: job.job.finishing(),
            },
        );
    }
    for (ticket, at) in &reading.lapsed {
        slots.insert(ticket.clone(), Slot::Lapsed { at: *at });
    }
    let mut unconfirmed = simulated.clone();
    // A simulated regrant must not hide a real lapse. Take the last relevant
    // event, excluding this read's unrecorded grants.
    for line in reading
        .lines
        .iter()
        .rev()
        .filter(|l| l.event != Event::Granted)
        .chain(history.iter().rev())
    {
        if unconfirmed.is_empty() {
            break;
        }
        match line.event {
            Event::Lapsed => {
                if unconfirmed.remove(line.ticket.as_str()) {
                    slots.insert(line.ticket.clone(), Slot::Lapsed { at: line.at });
                }
            }
            Event::Granted
            | Event::Started
            | Event::Freed
            | Event::Redeemed
            | Event::Revoked
            | Event::LaunchFailed
            | Event::Left
            | Event::OwnerPaused => {
                unconfirmed.remove(line.ticket.as_str());
            }
            Event::Startable | Event::Waiting | Event::Collision | Event::Seen => (),
        }
    }
    for grant in &reading.granted {
        if !simulated.contains(grant.ticket.as_str()) {
            slots.insert(grant.ticket.clone(), Slot::Granted { at: Some(grant.at) });
        }
    }
    if let Some(admission) = &reading.admission {
        for launch in &admission.launching {
            slots.insert(launch.ticket.clone(), Slot::Granted { at: None });
        }
    }
    slots
}
