//! Native Dashboard and shell.
mod columns;
mod graph;
mod model;
mod navigation;
mod theme;
mod view;
mod watch;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use model::Model;
use navigation::{Effect, Event, State};
use std::{
    collections::BTreeSet,
    env, io,
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

struct Shell {
    model: Option<Model>,
    started: Instant,
    repo: usize,
    columns: columns::Viewport,
    graph: graph::Viewport,
    selected: Option<String>,
    screen: State,
    live: Option<BTreeSet<String>>,
    poll: Option<gpui::Task<()>>,
}
impl Shell {
    fn new(path: PathBuf, window: &mut gpui::Window, cx: &mut Context<Self>) -> Self {
        let started = Instant::now();
        cx.spawn(async move |this, cx| {
            loop {
                let config = path.clone();
                let mut model = cx
                    .background_spawn(async move { Model::read(&config) })
                    .await;
                let watch = model.watch.take();
                if this
                    .update(cx, |shell, cx| shell.install(model, cx))
                    .is_err()
                {
                    break;
                }
                let Some(watch) = watch else {
                    break;
                };
                if let Err(error) = watch.changed().await {
                    drop(this.update(cx, |shell, cx| {
                        if let Some(model) = &mut shell.model {
                            model
                                .notices
                                .push(format!("File watching stopped: {error}."));
                            cx.notify();
                        }
                    }));
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
            }
        })
        .detach();
        cx.observe_window_visibility(window, |shell, visibility, _, cx| {
            shell.poll = visibility.is_visible().then(|| Self::poll(cx));
        })
        .detach();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(201))
                .await;
            this.update(cx, |shell, cx| {
                if shell.model.is_none() {
                    cx.notify();
                }
            })
        })
        .detach_and_log_err(cx);
        Self {
            model: None,
            started,
            repo: 0,
            columns: columns::Viewport::default(),
            graph: graph::Viewport::default(),
            selected: None,
            screen: State::Dashboard,
            live: None,
            poll: window.is_visible().then(|| Self::poll(cx)),
        }
    }
    fn install(&mut self, model: Model, cx: &mut Context<Self>) {
        let old = self.model.as_ref().and_then(|m| m.repos.get(self.repo));
        if let Some(index) = old.and_then(|r| model.repos.iter().position(|new| new.root == r.root))
        {
            self.repo = index;
        } else {
            self.repo = 0;
            self.navigate(Event::Switch, cx);
        }
        self.graph.invalidate();
        self.model = Some(model);
        cx.notify();
    }
    fn poll(cx: &Context<Self>) -> gpui::Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let snapshot = cx
                    .background_spawn(async { docket_core::graph::live_tickets() })
                    .await;
                if this
                    .update(cx, |shell, cx| {
                        match snapshot {
                            Ok(ids) if shell.live.as_ref() != Some(&ids) => shell.live = Some(ids),
                            // Unavailable Herdr means use the on-disk ticket status.
                            Err(_) if shell.live.is_some() => shell.live = None,
                            Ok(_) | Err(_) => return,
                        }
                        shell.graph.invalidate();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_secs(15))
                    .await;
            }
        })
    }
    fn navigate(&mut self, event: Event, cx: &mut Context<Self>) {
        if let Ok(next) = navigation::step(self.screen, event) {
            if event == Event::Switch {
                self.columns = columns::Viewport::default();
            }
            if event == Event::Switch || event == Event::ShowGraph {
                self.graph = graph::Viewport::default();
            }
            self.screen = next.to;
            for effect in next.effects {
                match effect {
                    Effect::Clear => self.selected = None,
                }
            }
            cx.notify();
        }
    }
}

/// Launch the native user interface without requiring a repository in the current directory.
/// # Errors
/// Returns an error when no config directory is available or the window cannot open.
pub fn run() -> io::Result<()> {
    let path = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|h| h.join(".config")))
        .ok_or_else(|| io::Error::other("no user config directory"))?
        .join("docket/config.toml");
    let (result, failure) = mpsc::channel();
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            app_id: Some(String::from("docket")),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        let opening = cx.open_window(options, move |window, cx| {
            window.set_window_title("docket");
            cx.new(|cx| Shell::new(path, window, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opening.await {
                drop(result.send(io::Error::other(e.to_string())));
                cx.update(|cx| cx.quit());
            } else {
                cx.update(|cx| cx.activate(true));
            }
        })
        .detach();
    });
    failure.try_recv().map_or(Ok(()), Err)
}
