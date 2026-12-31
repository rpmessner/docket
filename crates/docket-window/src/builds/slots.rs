use crate::{Shell, model};
use docket_core::{
    capacity::Limits,
    coordinator::Config,
    herdr::Snapshot,
    slots::{
        collision::PullRoster,
        reading::{Allocation, Reading},
    },
};
use std::{collections::BTreeMap, io, path::PathBuf};

/// Evidence available to the window's capacity reader. The reader lives at the
/// CLI boundary so the window and the command run the same machine transaction.
#[derive(Debug)]
pub struct SlotInput {
    pub config: Config,
    pub limits: Limits,
    pub roots: Vec<PathBuf>,
    pub collision_rosters: BTreeMap<PathBuf, PullRoster>,
}

#[derive(Debug)]
pub struct SlotObservation {
    pub snapshot: Option<Snapshot>,
    pub slots: SlotReading,
    pub allocation: Option<Allocation>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum SlotReading {
    #[default]
    Loading,
    Ranked(Box<Reading>),
    Paused(String),
}

impl SlotReading {
    pub(crate) fn observe(
        request: Option<(&mut SlotReader, SlotInput)>,
    ) -> (io::Result<Snapshot>, (Self, Option<Allocation>)) {
        match request.map(|(read, input)| read(input)) {
            Some(Ok(observed)) => (
                observed
                    .snapshot
                    .ok_or_else(|| io::Error::other("Herdr unavailable")),
                (observed.slots, observed.allocation),
            ),
            Some(Err(error)) => (
                docket_core::herdr::window_snapshot(),
                (Self::paused(&error), None),
            ),
            None => (docket_core::herdr::window_snapshot(), (Self::Loading, None)),
        }
    }

    #[must_use]
    pub fn paused(error: &io::Error) -> Self {
        Self::Paused(model::io_reason(error))
    }
}

pub type SlotReader = Box<dyn FnMut(SlotInput) -> io::Result<SlotObservation> + Send>;

impl Shell {
    pub(crate) fn set_slots(
        &mut self,
        (slots, allocation): (SlotReading, Option<Allocation>),
    ) -> bool {
        let Some(previous) = self.slots.as_mut() else {
            return false;
        };
        let changed = *previous != slots || self.allocation != allocation;
        *previous = slots;
        self.allocation = allocation;
        changed
    }

    pub(crate) fn slot_input(&self) -> Option<SlotInput> {
        let model = self.model.as_ref()?;
        model.limits.global?;
        let roots: Vec<_> = model
            .repos
            .iter()
            .filter(|r| r.readable().is_some())
            .map(|r| r.root.clone())
            .collect();
        // Don't turn a review into a start while the first pull listing is in flight.
        if roots.iter().any(|root| !self.pulls.settled(root)) {
            return None;
        }
        let collision_rosters = roots
            .iter()
            .filter_map(|root| Some((root.clone(), self.pulls.collision_roster(root)?)))
            .collect();
        Some(SlotInput {
            config: model.routing.clone(),
            limits: model.limits.clone(),
            roots,
            collision_rosters,
        })
    }

    pub(crate) fn ranked_slots(&self) -> Option<&SlotReading> {
        self.model.as_ref()?.limits.global?;
        self.slots.as_ref()
    }
}
