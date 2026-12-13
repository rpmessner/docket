//! Native Dashboard and shell.
mod model;
mod navigation;
mod view;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use model::Model;
use navigation::{Effect, Event, State};
use std::{
    env, io,
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

struct Shell {
    model: Option<Model>,
    started: Instant,
    repo: usize,
    selected: Option<String>,
    screen: State,
}
impl Shell {
    fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let started = Instant::now();
        let read = cx.background_spawn(async move { Model::read(&path) });
        cx.spawn(async move |this, cx| {
            let model = read.await;
            this.update(cx, |shell, cx| {
                shell.model = Some(model);
                cx.notify();
            })
        })
        .detach_and_log_err(cx);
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
            selected: None,
            screen: State::Dashboard,
        }
    }
    fn navigate(&mut self, event: Event, cx: &mut Context<Self>) {
        if let Ok(next) = navigation::step(self.screen, event) {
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
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        let opening = cx.open_window(options, move |window, cx| {
            window.set_window_title("docket");
            cx.new(|cx| Shell::new(path, cx))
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
