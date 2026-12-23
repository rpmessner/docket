//! The approval picture preview shares the image queue and viewer with review evidence.
use super::{Shell, approved::invoke};
use crate::{
    kit, machines,
    theme::{Icon, Theme},
    viewer::Viewer,
};
use docket_core::{Ticket, ticket_pictures, work_approval::Visual};
use gpui::{Div, RenderImage, Stateful, Task, div, img, prelude::*, px, rgb};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

#[derive(Clone)]
pub(crate) enum Target {
    Local(Arc<()>),
    Paired(machines::Source),
}

pub(crate) type Picture = Result<Arc<RenderImage>, &'static str>;

#[derive(PartialEq, Eq)]
struct Card {
    root: PathBuf,
    ticket: String,
    paths: Vec<String>,
}

pub(super) struct Local {
    card: Card,
    id: Arc<()>,
    loaded: BTreeMap<String, Picture>,
    pending: Option<Task<()>>,
}

docket_fsm::machine! {
    states { Idle, Fetching }
    events { Demand, Reply }
    effects { Fetch, Settle }
    refusals { Busy, Stale }
    transitions {
        Idle + Demand => Fetching / [Fetch];
        Fetching + Reply => Idle / [Settle];
    }
    refuse {
        Fetching + Demand => Busy;
        Idle + Reply => Stale;
    }
}

impl Local {
    const fn state(&self) -> State {
        if self.pending.is_some() {
            State::Fetching
        } else {
            State::Idle
        }
    }
}

fn view_button(
    button: Stateful<Div>,
    target: &Target,
    paths: &[&str],
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let target = target.clone();
    let paths: Vec<_> = paths.iter().map(|path| (*path).to_owned()).collect();
    invoke(button, cx, move |shell, cx| {
        if let Ok(viewer) = Viewer::defect(target.clone(), paths.clone()) {
            shell.viewer = Some(viewer);
            cx.notify();
        }
    })
}

fn missing(ticket: &Ticket, visual: Option<&Visual>, t: Theme) -> Option<Div> {
    let hint = if ticket_pictures::names_picture_in_prose(ticket) {
        "The ticket names a file. Attach it to show the picture here."
    } else if ticket_pictures::is_visual_bug(ticket, visual) {
        "Attach a picture that shows the defect."
    } else {
        return None;
    };
    let title = "No picture attached";
    Some(
        div()
            .flex()
            .gap_2()
            .rounded_md()
            .p_2()
            .bg(rgb(t.surface))
            .child(Icon::Document.draw(14., t.muted))
            .child(
                div()
                    .text_xs()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().map(crate::hit!(title)).child(title))
                    .child(
                        div()
                            .map(crate::hit!(hint))
                            .text_color(rgb(t.muted))
                            .child(hint),
                    ),
            ),
    )
}

impl Shell {
    pub(crate) fn prepare_defect_pictures(&mut self, cx: &mut Context<Self>) {
        let card = self.desk_go_picture_ticket().and_then(|(repo, ticket)| {
            let refs = ticket_pictures::references(ticket);
            (!refs.is_empty()).then(|| Card {
                root: repo.root.clone(),
                ticket: ticket.id.clone(),
                paths: refs.into_iter().map(str::to_owned).collect(),
            })
        });
        if self.go.pictures.as_ref().map(|local| &local.card) != card.as_ref() {
            if self
                .viewer
                .as_ref()
                .is_some_and(|v| matches!(v.current_defect(), Some((Target::Local(_), _))))
            {
                self.viewer = None;
            }
            self.go.pictures = card.map(|card| Local {
                card,
                id: Arc::default(),
                loaded: BTreeMap::new(),
                pending: None,
            });
        }
        let Some(local) = self.go.pictures.as_mut() else {
            return;
        };
        let Some(lead) = local.card.paths.first() else {
            return;
        };
        let current = self
            .viewer
            .as_ref()
            .and_then(Viewer::current_defect)
            .and_then(|(target, url)| {
                matches!(target, Target::Local(id) if Arc::ptr_eq(id, &local.id)).then_some(url)
            });
        local
            .loaded
            .retain(|path, _| path == lead || current == Some(path));
        let Some(url) = current
            .into_iter()
            .chain([lead.as_str()])
            .find(|url| !local.loaded.contains_key(*url))
        else {
            return;
        };
        if !step(local.state(), Event::Demand)
            .is_ok_and(|change| change.effects.contains(&Effect::Fetch))
        {
            return;
        }
        let id = Arc::clone(&local.id);
        let root = local.card.root.clone();
        let url = url.to_owned();
        let loader = self.picture_loader_for(None);
        let task = cx.spawn(async move |this, cx| {
            let picture = loader
                .ticket_picture(root, url.clone(), cx.background_executor().clone())
                .await;
            drop(this.update(cx, |shell, cx| {
                let Some(local) = shell
                    .go
                    .pictures
                    .as_mut()
                    .filter(|local| Arc::ptr_eq(&local.id, &id))
                else {
                    return;
                };
                if step(local.state(), Event::Reply)
                    .is_ok_and(|change| change.effects.contains(&Effect::Settle))
                {
                    local.pending = None;
                    local.loaded.insert(url, picture);
                    cx.notify();
                }
            }));
        });
        if let Some(local) = &mut self.go.pictures {
            local.pending = Some(task);
        }
    }

    pub(crate) fn defect_image(&self, target: &Target, url: &str) -> Option<&Picture> {
        match target {
            Target::Local(id) => self
                .go
                .pictures
                .as_ref()
                .filter(|local| Arc::ptr_eq(&local.id, id))?
                .loaded
                .get(url),
            Target::Paired(source) => self.machines.defect_gallery(source)?.loaded.get(url),
        }
    }

    pub(crate) fn defect_image_status(
        &self,
        target: &Target,
        url: &str,
        retry: impl Into<gpui::ElementId>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let status = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .h_full()
            .gap_1()
            .p_2()
            .text_xs()
            .text_color(rgb(t.muted));
        if self.defect_image(target, url).is_none() {
            return status.child("Loading pictures…");
        }
        let target = target.clone();
        let url = url.to_owned();
        status.child("Image unavailable").child(invoke(
            kit::named_link(t, retry, "Retry images".into(), Icon::Refresh),
            cx,
            move |shell, cx| {
                match &target {
                    Target::Local(id) => {
                        if let Some(local) = shell
                            .go
                            .pictures
                            .as_mut()
                            .filter(|local| Arc::ptr_eq(&local.id, id))
                        {
                            local.loaded.remove(&url);
                        }
                    }
                    Target::Paired(source) => shell.machines.retry_images(source, Some(&url)),
                }
                cx.notify();
            },
        ))
    }

    pub(in crate::go) fn defect_pictures(
        &self,
        ticket: &Ticket,
        visual: Option<&Visual>,
        repo: Option<&docket_core::Repository>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let paths = ticket_pictures::references(ticket);
        let Some(lead) = paths.first() else {
            return missing(ticket, visual, t);
        };
        let mut card = div()
            .relative()
            .flex()
            .flex_col()
            .gap_1()
            .items_start()
            .text_xs();
        let target = if let Some(repo) = repo {
            let local =
                self.go.pictures.as_ref().filter(|local| {
                    local.card.ticket == ticket.id && local.card.root == repo.root
                })?;
            Target::Local(Arc::clone(&local.id))
        } else {
            let gallery = self.machines.work_gallery(&ticket.id)?;
            card = card.child(gallery.visibility(cx));
            Target::Paired(Arc::clone(&gallery.source))
        };
        let frame = div().w(px(252.)).h(px(140.)).max_w_full();
        let face = div()
            .size_full()
            .overflow_hidden()
            .rounded_md()
            .border_1()
            .border_color(rgb(t.control_border()))
            .bg(rgb(t.well));
        let key = |part: &str| gpui::SharedString::from(format!("defect-{part}-{}", ticket.id));
        let preview = match self.defect_image(&target, lead) {
            Some(Err(_)) => frame
                .child(face.child(self.defect_image_status(&target, lead, key("retry"), t, cx)))
                .into_any_element(),
            pending_or_ready => {
                let content = if let Some(Ok(image)) = pending_or_ready {
                    img(Arc::clone(image))
                        .size_full()
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element()
                } else {
                    self.defect_image_status(&target, lead, key("retry"), t, cx)
                        .into_any_element()
                };
                let label = "Open defect picture";
                view_button(
                    kit::preview(
                        t,
                        key("preview"),
                        label.into(),
                        frame.child(face.child(content)),
                    )
                    .map(crate::hit!(label)),
                    &target,
                    &paths,
                    cx,
                )
                .into_any_element()
            }
        };
        let count = paths.len();
        let link = if count == 1 {
            "View picture".into()
        } else {
            format!("View all {count} pictures")
        };
        let open = div()
            .flex()
            .items_center()
            .gap_1()
            .text_color(rgb(t.accent))
            .child(link.clone())
            .child(Icon::Right.draw(12., t.accent))
            .id(key("count"))
            .role(gpui::Role::Button)
            .map(crate::hit!(link.clone()))
            .aria_label(link)
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .hover(Styled::underline)
            .focus_visible(|style| kit::ring(style, t));
        Some(
            card.child(div().text_color(rgb(t.muted)).child(if count == 1 {
                "Defect picture"
            } else {
                "Defect pictures"
            }))
            .child(preview)
            .child(view_button(open, &target, &paths, cx)),
        )
    }
}
