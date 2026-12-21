use super::{Div, Pull, Theme, div, rgb};
use docket_core::pull::receipt::{ChangeCheck, ProjectType, Requirement, TypedPolicy};
use gpui::{prelude::*, px};

pub(super) fn name(pull: &Pull) -> Option<&'static str> {
    match pull.current_merge_info()?.project_type {
        ProjectType::Personal => Some("Personal"),
        ProjectType::Prototyping => Some("Prototyping"),
        ProjectType::Production => Some("Production"),
        ProjectType::Unknown => None,
    }
}

pub(super) fn label(t: Theme, name: &'static str) -> Div {
    div()
        .flex_none()
        .text_color(rgb(t.muted))
        .map(crate::hit!(name))
        .child(format!("· {name}"))
}

const PROTECTED: &str = "Needs Approve: changes protected paths";

fn reasons(pull: &Pull) -> [Option<&'static str>; 2] {
    let Some(info) = pull.current_merge_info() else {
        return [None, None];
    };
    let Some(TypedPolicy::Evaluated {
        gate,
        review,
        changes,
    }) = info.outstanding_policy
    else {
        return [None, None];
    };
    match (info.project_type, changes) {
        (ProjectType::Production | ProjectType::Unknown, _) | (_, ChangeCheck::OneWay) => {
            [None, None]
        }
        (_, ChangeCheck::ProtectedPath) => [Some(PROTECTED), None],
        (ProjectType::Personal, ChangeCheck::Clear | ChangeCheck::Unreadable) => [
            (gate == Requirement::Unmet).then_some("Waiting for gate at this head"),
            (review == Some(Requirement::Unmet)).then_some("Waiting for review at this head"),
        ],
        (ProjectType::Prototyping, ChangeCheck::Clear | ChangeCheck::Unreadable) => [
            (gate == Requirement::Unmet).then_some("Waiting for build and tests at this head"),
            None,
        ],
    }
}

pub(super) fn chips(t: Theme, pull: &Pull) -> impl Iterator<Item = Div> + '_ {
    reasons(pull).into_iter().flatten().map(move |text| {
        let color = if text == PROTECTED {
            t.needs_you
        } else {
            t.muted
        };
        t.pill(color)
            .text_size(px(11.5))
            .map(crate::hit!(format!("{} {text}", pull.url)))
            .child(text)
    })
}
