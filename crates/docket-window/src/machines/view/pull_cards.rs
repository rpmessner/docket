use super::{
    Click, Machines, Phase, Project, Reviewed, Shell, State, Target, Theme, line, row, stack,
    status,
};
use crate::{machines::transport, pulls::images};
use docket_core::{
    pull::sent_back::Delivery,
    remote::{ImageRequest, Pull},
};
use gpui::{Div, RenderImage, SharedString, img, prelude::*, px};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Picture {
    req: ImageRequest,
    state: images::State,
    image: Option<Arc<RenderImage>>,
}
impl Picture {
    fn finish(&mut self, image: Option<Arc<RenderImage>>) {
        let event = if image.is_some() {
            images::Event::Loaded
        } else {
            images::Event::Unavailable
        };
        if let Ok(change) = images::step(self.state, event) {
            self.state = change.to;
            self.image = image;
        }
    }
}
fn summary(p: &Pull, urls: &[String], cx: &Context<Shell>) -> Div {
    let line = |text| super::text_line(super::Pane::Pulls, cx, text);
    let mut card = stack();
    let body = p
        .body
        .lines()
        .filter(|line| {
            let Some((_, dest)) = line
                .trim()
                .strip_prefix("![")
                .and_then(|s| s.split_once("]("))
            else {
                return true;
            };
            !urls
                .iter()
                .any(|url| dest.strip_suffix(')') == Some(url.as_str()))
        })
        .collect::<Vec<_>>()
        .join("\n");
    if !body.is_empty() {
        card = card.child(line(body));
    }
    let d = &p.details;
    let merge = match d.mergeable.as_deref() {
        Some("CONFLICTING") => "Conflicts",
        Some("MERGEABLE") => "No conflicts",
        _ => "Conflicts unknown",
    };
    card = card.child(line(format!(
        "{}   ·   {merge}",
        p.oid.get(..7).unwrap_or(&p.oid)
    )));
    for c in d.checks.iter().flatten() {
        let name = c
            .name
            .as_ref()
            .or(c.context.as_ref())
            .map_or("Check", String::as_str);
        card = card.child(line(format!(
            "{name} · {}",
            c.result().or(c.status.as_deref()).unwrap_or("Unknown")
        )));
    }
    for file in d.files.iter().flatten() {
        card = card.child(line(format!(
            "{}   +{} −{}",
            file.path, file.additions, file.deletions
        )));
    }
    card
}
impl Machines {
    pub(super) fn pull_card(
        &self,
        project: &Project,
        p: &Pull,
        name: &str,
        t: Theme,
        cx: &Context<Shell>,
    ) -> Div {
        let source = format!("{name} · {}", project.name);
        let (mut details, mut fix) = self.pull_details(project, p, t, cx);
        let chat = self.far_chat(&project.key, p.details.issue_ticket.as_deref(), t, cx);
        // Leave the original far layout alone on pulls without a linked ticket.
        if chat.is_none()
            && let Some(button) = fix.take()
        {
            details = details.child(row().child(button));
        }
        Shell::read_only_pull(t, &source, name, p, cx)
            .child(details)
            .child(
                row().flex_wrap().children(chat).children(fix).child(
                    crate::kit::primary(
                        t,
                        SharedString::from(format!("far-approve-{}-{}", project.key, p.number)),
                        "Approve".into(),
                        crate::kit::State::Disabled,
                    )
                    .tooltip(move |_, cx| {
                        cx.new(|_| {
                            crate::connection::Tip(
                                "Pull approval is unavailable on another machine.".into(),
                                t,
                            )
                        })
                        .into()
                    }),
                ),
            )
            .when(p.fix_op().is_none(), |card| {
                card.child(t.read_only_note(name))
            })
    }
    fn pull_details(
        &self,
        project: &Project,
        p: &Pull,
        t: Theme,
        cx: &Context<Shell>,
    ) -> (Div, Option<gpui::Stateful<Div>>) {
        let d = &p.details;
        let urls: Vec<_> = images::screenshot_urls(&crate::markdown::parse(&p.body))
            .into_iter()
            .filter(|url| {
                d.image_version.is_some()
                    && docket_core::forge::image_endpoint(&p.url, &p.body, url).is_some()
            })
            .collect();
        let mut card = summary(p, &urls, cx);
        let (Some(s), Some(machine)) = (self.session(), self.current()) else {
            return (card, None);
        };
        let Some(data) = &s.data else {
            return (card, None);
        };
        let key = Target {
            machine: machine.clone(),
            project: project.key.clone(),
            id: p.url.clone(),
            step: false,
        };
        if let Some(version) = &d.image_version {
            for url in urls {
                let req = ImageRequest {
                    v: 1,
                    read: "detail".into(),
                    store: data.store.clone(),
                    project: project.key.clone(),
                    target: p.url.clone(),
                    version: version.clone(),
                    image: url,
                };
                card = card.child(self.picture_row(&key, req, t, cx));
            }
        }
        if let Some(saved) = &d.sent_back {
            let delivery = match &saved.delivery {
                Delivery::Local => "No coordinator",
                Delivery::Failed(_) => "Notice not delivered",
                Delivery::Unknown => "Notice delivery unknown",
                Delivery::Sent(_) => "Coordinator notified",
            };
            card = card.child(super::text_line(
                super::Pane::Pulls,
                cx,
                format!("Sent back · {delivery}"),
            ));
        }
        let Some(version) = &d.fix_version else {
            return (card, None);
        };
        let online = s.fresh(&key, version);
        let reviewed = Reviewed::Pull {
            pull_version: version.clone(),
            head: p.oid.clone(),
        };
        let mut retry = false;
        if let Some(decision) = self.answers.find(&key)
            && (decision.pending() || decision.reviewed.version() == version)
        {
            card = card.child(super::text_line(super::Pane::Pulls, cx, status(decision)));
            retry = decision.phase == Phase::Retryable && decision.reviewed.version() == version;
            if (decision.pending() && !retry) || decision.phase == Phase::Confirmed {
                return (card, None);
            }
        }
        let Some(op) = p.fix_op().filter(|_| online) else {
            return (card, None);
        };
        let (label, click) = if retry {
            ("Send again", Click::Retry)
        } else if op == "send_back" {
            ("Send back for a fix", Click::Fix(op))
        } else {
            ("Retry notice", Click::Fix(op))
        };
        let id = SharedString::from(format!("fix-{}-{}", key.project, key.id));
        let fix = t
            .button(id, label.into(), true)
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.far_click(&key, &reviewed, click.clone(), cx);
            }));
        (card, Some(fix))
    }

    fn picture_row(&self, key: &Target, req: ImageRequest, t: Theme, cx: &Context<Shell>) -> Div {
        let Some(s) = self.session() else {
            return row();
        };
        let picture = s.picture.as_ref().filter(|pic| pic.req == req);
        if let Some(image) = picture.and_then(|pic| pic.image.as_ref()) {
            return row().map(crate::hit!("Pull image")).child(
                img(Arc::clone(image))
                    .w_full()
                    .h(px(160.))
                    .object_fit(gpui::ObjectFit::Contain),
            );
        }
        if picture.is_some_and(|p| p.state == images::State::Loading) {
            return line("Loading image…".into());
        }
        if s.state != State::Connected
            || s.picture
                .as_ref()
                .is_some_and(|p| p.state == images::State::Loading)
        {
            return row();
        }
        let label = if picture.is_some() {
            "Retry image"
        } else {
            "Load image"
        };
        let id = SharedString::from(format!(
            "image-{}-{}-{}",
            req.project, req.target, req.image
        ));
        let machine = key.machine.clone();
        row().child(
            t.button(id, label.into(), false)
                .border_1()
                .border_color(gpui::rgb(t.border))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    if shell.machines.current() == Some(&machine) {
                        shell.load_far_picture(req.clone(), cx);
                    }
                })),
        )
    }
}
impl Shell {
    fn load_far_picture(&mut self, req: ImageRequest, cx: &mut Context<Self>) {
        let m = &mut self.machines;
        let Some(route) = m
            .routes
            .iter()
            .find(|r| Some(&r.key) == m.current() && r.state == "connected")
            .cloned()
        else {
            return;
        };
        let Some(s) = m.session_mut().filter(|s| s.state == State::Connected) else {
            return;
        };
        let state = s
            .picture
            .as_ref()
            .filter(|p| p.req == req)
            .map_or(images::State::Idle, |p| p.state);
        let Ok(change) = images::step(state, images::Event::Click) else {
            return;
        };
        if !change.effects.contains(&images::Effect::Fetch) {
            return;
        }
        s.picture = Some(Picture {
            req: req.clone(),
            state: change.to,
            image: None,
        });
        #[cfg(test)]
        if let Some(picture) = &mut s.picture {
            let mut bytes = std::io::Cursor::new(Vec::new());
            let sample = image::RgbaImage::from_fn(400, 90, |x, y| {
                if (12..90).contains(&x) && (36..72).contains(&y) {
                    image::Rgba([137, 180, 250, 255])
                } else {
                    image::Rgba([30, 30, 46, 255])
                }
            });
            sample
                .write_to(&mut bytes, image::ImageFormat::Png)
                .unwrap();
            picture.finish(Some(images::decode(bytes.get_ref()).unwrap()));
        }
        cx.notify();
        if cfg!(test) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let key = route.key.clone();
            let query = req.clone();
            let image = cx
                .background_spawn(async move {
                    let bytes = transport::picture(&route, &query)?;
                    let Ok(decoded) = images::decode(&bytes) else {
                        return None;
                    };
                    Some(decoded)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                if let Some(pic) = shell
                    .machines
                    .sessions
                    .get_mut(&key)
                    .and_then(|s| s.picture.as_mut())
                    .filter(|p| p.req == req)
                {
                    pic.finish(image);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
}
