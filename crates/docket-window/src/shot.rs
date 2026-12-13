use crate::Shell;
use gpui::{AppContext, HeadlessAppContext};
use std::{io::Cursor, sync::Arc};

impl Shell {
    // Wayland's PlatformWindow lacks readback. Use GPUI's offscreen WGPU
    // atlas and the very same Render implementation over the live snapshot.
    pub(super) fn shot(&mut self) -> Result<Vec<u8>, String> {
        let snapshot = Self {
            model: self.model.take(),
            started: self.started,
            repo: self.repo,
            time_view: self.time_view,
            pulls: self.pulls.snapshot(),
            graph: std::mem::take(&mut self.graph),
            selected: self.selected.clone(),
            document: self.document.clone(),
            drawer: std::mem::take(&mut self.drawer),
            inbox: self.inbox.snapshot(),
            viewer: self.viewer.clone(),
            evidence: self.evidence.clone(),
            screen: self.screen,
            live: self.live.clone(),
            scroll: self.scroll.copy(),
            ..Self::empty(None)
        };
        let mut app = HeadlessAppContext::with_platform(
            gpui_platform::current_platform(true).text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        let root = app.new(|_| snapshot);
        // Return the borrowed model and graph even if opening or readback fails.
        let result = (|| {
            let handle = app
                .open_window(self.size, |_, _| root.clone())
                .map_err(|e| e.to_string())?
                .into();
            app.simulate_window_scale_factor_change(handle, self.scale);
            app.run_until_parked();
            app.update_window(handle, |_, window, cx| window.draw(cx).clear(cx))
                .map_err(|e| e.to_string())?;
            app.capture_screenshot(handle).map_err(|e| e.to_string())
        })();
        root.update(&mut app, |snapshot, _| {
            self.inbox.restore_exits(&mut snapshot.inbox);
            self.model = snapshot.model.take();
            self.drawer = std::mem::take(&mut snapshot.drawer);
            self.graph = std::mem::take(&mut snapshot.graph);
        });
        let image = result?;
        let mut png = Cursor::new(Vec::new());
        image
            .write_to(&mut png, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(png.into_inner())
    }
}
