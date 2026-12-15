//! Throwaway read-only latency trial. No local Shell, control socket or watches.
mod reader;
use gpui::{App, Bounds, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size};
use reader::{Pages, Sample, TABS};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

docket_fsm::machine! {
    states { Idle, Loading }
    events { Refresh, Finish }
    effects { Fetch, Install }
    refusals { Busy, NotStarted }
    transitions {
        Idle + Refresh => Loading / [Fetch];
        Loading + Finish => Idle / [Install];
    }
    refuse {
        Loading + Refresh => Busy;
        Idle + Finish => NotStarted;
    }
}

#[derive(Clone)]
struct Target {
    machine: String,
    repo: String,
    log: PathBuf,
}
struct Update {
    result: Result<Pages, String>,
    ms: u128,
    saved: bool,
}
impl Target {
    fn fetch(&self) -> Update {
        let (result, sample) = reader::read(|args| reader::exec(&self.machine, &self.repo, args));
        Update {
            result,
            ms: sample.total_ms,
            saved: self.record(&sample).is_ok(),
        }
    }
    fn record(&self, sample: &Sample) -> io::Result<()> {
        let mut line = serde_json::to_vec(sample)?;
        line.push(b'\n');
        docket_platform::journal_options()
            .create(true)
            .append(true)
            .open(&self.log)?
            .write_all(&line)
    }
}

#[derive(Clone, Default)]
struct Snapshot {
    pages: Pages,
    received: Option<Instant>,
    error: Option<String>,
    duration: Option<u128>,
    log_failed: bool,
}
impl Snapshot {
    fn install(&mut self, update: Update, now: Instant) {
        self.duration = Some(update.ms);
        self.log_failed = !update.saved;
        match update.result {
            Ok(pages) => {
                self.pages = pages;
                self.received = Some(now);
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn status(&self, now: Instant) -> String {
        let Some(ms) = self.duration else {
            return "Loading remote data…".into();
        };
        let age = self.received.map_or_else(
            || "No snapshot".to_owned(),
            |at| {
                format!(
                    "{}snapshot · {} s old",
                    if self.error.is_some() { "Stale " } else { "" },
                    now.saturating_duration_since(at).as_secs()
                )
            },
        );
        format!("Last refresh · {ms} ms     {age}")
    }
}

#[derive(Clone)]
struct View {
    target: Target,
    snapshot: Snapshot,
    phase: State,
    tab: usize,
    next: Instant,
}
impl View {
    fn new(target: Target) -> Self {
        Self {
            target,
            snapshot: Snapshot::default(),
            phase: State::Idle,
            tab: 0,
            next: Instant::now(),
        }
    }
    fn start(target: Target, cx: &mut Context<Self>) -> Self {
        let mut view = Self::new(target);
        view.refresh(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this
                    .update(cx, |view, cx| {
                        if Instant::now() >= view.next {
                            view.refresh(cx);
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        view
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let Ok(Step {
            to,
            effects: [Effect::Fetch],
        }) = step(self.phase, Event::Refresh)
        else {
            return;
        };
        self.phase = to;
        cx.notify();
        let target = self.target.clone();
        cx.spawn(async move |this, cx| {
            let update = cx.background_spawn(async move { target.fetch() }).await;
            drop(this.update(cx, |view, cx| {
                if let Ok(Step {
                    to,
                    effects: [Effect::Install],
                }) = step(view.phase, Event::Finish)
                {
                    view.phase = to;
                    let now = Instant::now();
                    view.next = now.checked_add(Duration::from_secs(10)).unwrap_or(now);
                    view.snapshot.install(update, now);
                    cx.notify();
                }
            }));
        })
        .detach();
    }
    fn content(&self) -> impl IntoElement {
        let list = div()
            .id(("page", self.tab))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p_4();
        let Some(rows) = self.snapshot.pages.get(self.tab) else {
            return list;
        };
        if self.snapshot.received.is_none() {
            return list;
        }
        if rows.is_empty() {
            let empty = match self.tab {
                0 => "No Go tickets in this checkout.",
                1 => "No questions waiting for the owner.",
                _ => "No open pull requests.",
            };
            return list.child(div().p_4().text_color(rgb(0x00b6_c5d9)).child(empty));
        }
        list.children(rows.iter().map(|card| {
            div()
                .mb_3()
                .rounded_lg()
                .bg(rgb(0x0020_2c3c))
                .p_4()
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_size(px(16.))
                        .child(card.title.clone()),
                )
                .child(
                    div()
                        .mt_2()
                        .text_color(rgb(0x00c2_d0df))
                        .child(card.detail.clone()),
                )
        }))
    }
}
impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = rgb(0x0080_ded1);
        let muted = rgb(0x00b6_c5d9);
        let busy = self.phase == State::Loading;
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0012_1b28))
            .text_color(rgb(0x00ec_f2fb))
            .text_size(px(14.))
            .line_height(px(21.))
            .child(
                div()
                    .px_5()
                    .pt_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(self.target.machine.clone())
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(accent)
                                    .child("REMOTE  /  READ ONLY"),
                            ),
                    )
                    .child(
                        div()
                            .id("refresh")
                            .rounded_md()
                            .px_3()
                            .py_2()
                            .bg(rgb(0x0028_394e))
                            .child(if busy { "Refreshing…" } else { "Refresh" })
                            .when(!busy, |b| {
                                b.cursor_pointer()
                                    .hover(|s| s.bg(rgb(0x0035_4b65)))
                                    .on_click(cx.listener(|view, _, _, cx| view.refresh(cx)))
                            }),
                    ),
            )
            .child(
                div()
                    .px_5()
                    .py_2()
                    .text_color(muted)
                    .child(self.snapshot.status(Instant::now())),
            )
            .when_some(self.snapshot.error.clone(), |root, error| {
                root.child(
                    div()
                        .px_5()
                        .text_color(rgb(0x00ff_c17a))
                        .child(format!("{error} · Retrying automatically.")),
                )
            })
            .when(self.snapshot.log_failed, |root| {
                root.child(
                    div()
                        .px_5()
                        .text_color(rgb(0x00ff_c17a))
                        .child("Could not save refresh timings."),
                )
            })
            .child(
                div()
                    .px_5()
                    .flex()
                    .gap_5()
                    .border_b_1()
                    .border_color(rgb(0x0034_455b))
                    .children(TABS.into_iter().enumerate().map(|(i, label)| {
                        div()
                            .id(("tab", i))
                            .py_2()
                            .cursor_pointer()
                            .text_color(muted)
                            .hover(|s| s.text_color(accent))
                            .when(self.tab == i, |t| {
                                t.text_color(accent).border_b_2().border_color(accent)
                            })
                            .child(label)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.tab = i;
                                cx.notify();
                            }))
                    })),
            )
            .child(self.content())
    }
}

fn capture(target: Target, dir: &Path) -> io::Result<()> {
    let mut view = View::new(target);
    let update = view.target.fetch();
    if let Err(e) = &update.result {
        return Err(io::Error::other(e.clone()));
    }
    if !update.saved {
        return Err(io::Error::other("Cannot save timings"));
    }
    view.snapshot.install(update, Instant::now());
    for width in [658_u16, 1198] {
        for (tab, name) in ["go", "questions", "pulls"].into_iter().enumerate() {
            view.tab = tab;
            let png = docket_platform::capture(
                view.clone(),
                size(px(f32::from(width)), px(760.)),
                1.,
                |_| {},
            )
            .map_err(io::Error::other)?;
            docket_platform::save_capture(&dir.join(format!("{name}-{width}.png")), &png)?;
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [flag, machine, path, repo, rest @ ..] = args.as_slice() else {
        return Err(io::Error::other(
            "Use --machine NAME --repo PATH [--capture DIR]",
        ));
    };
    if flag != "--machine"
        || path != "--repo"
        || repo.is_empty()
        || repo.starts_with('-')
        || machine.is_empty()
        || machine.starts_with('-')
        || !machine
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
    {
        return Err(io::Error::other("Invalid --machine or --repo"));
    }
    let state = docket_platform::journal_dir()?;
    fs::create_dir_all(&state)?;
    let target = Target {
        machine: machine.clone(),
        repo: repo.clone(),
        log: state.join(format!("farview-{machine}.jsonl")),
    };
    match rest {
        [option, dir] if option == "--capture" => return capture(target, Path::new(dir)),
        [] => (),
        _ => return Err(io::Error::other("Unexpected arguments")),
    }
    let (result, failure) = mpsc::channel();
    docket_platform::application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(900.), px(760.)), cx);
        let options = WindowOptions {
            app_id: Some("docket-farview".into()),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        let opening = cx.open_window(options, move |window, cx| {
            window.set_window_title(&format!("docket · {} · read only", target.machine));
            cx.new(|cx| View::start(target, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opening.await {
                drop(result.send(io::Error::other(e.to_string())));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    failure.try_recv().map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_keeps_last_snapshot_and_age() {
        let mut snapshot = Snapshot::default();
        let now = Instant::now();
        let (result, _) = reader::read(reader::tests::fake);
        snapshot.install(
            Update {
                result,
                ms: 10,
                saved: true,
            },
            now,
        );
        let later = now.checked_add(Duration::from_secs(40)).expect("later");
        let (result, _) = reader::read(|_| Err("Link down".into()));
        snapshot.install(
            Update {
                result,
                ms: 500,
                saved: true,
            },
            later,
        );
        assert!(snapshot.pages[2][0].detail.contains("Try it"));
        assert!(snapshot.status(later).contains("Stale snapshot · 40 s old"));
        assert!(snapshot.error.expect("reason").contains("Link down"));
    }
    #[test]
    fn controls_can_only_fetch_or_install() {
        for row in TABLE {
            if let Ok(next) = row.result {
                assert!(matches!(next.effects, [Effect::Fetch] | [Effect::Install]));
            }
        }
        assert_eq!(step(State::Loading, Event::Refresh), Err(Refused::Busy));
    }
}
