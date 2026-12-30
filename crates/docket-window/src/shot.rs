use crate::Shell;

#[cfg(test)]
mod tests;

impl Shell {
    pub(super) fn shot(&mut self) -> Result<Vec<u8>, String> {
        self.shot_with(docket_platform::current_headless_renderer)
    }

    fn shot_with(&mut self, renderer: docket_platform::RendererFactory) -> Result<Vec<u8>, String> {
        let list_scroll = gpui::UniformListScrollHandle::default();
        list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(self.list_scroll.0.borrow().base_handle.offset());
        let saved_theme = self
            .model
            .as_mut()
            .filter(|m| !m.theme.is_pinned() && self.appearance.is_some())
            .map(|m| {
                let saved = m.theme;
                m.theme = saved.resolve(self.appearance).pinned();
                saved
            });
        let snapshot = Self {
            // This is the same viewport, not a resize that should dismiss a menu.
            size: self.size,
            machines: self.machines.snapshot(),
            pairing: self.pairing.clone(),
            list_scroll,
            model: self.model.take(),
            started: self.started,
            repo: self.repo,
            scope: std::mem::replace(&mut self.scope, crate::scope::Scope::Project),
            picker: self.picker.clone(),
            settings: self
                .settings
                .as_ref()
                .map(crate::view::SettingsScreen::for_picture),
            popup: self.popup.snapshot(),
            review: self.review.clone(),
            review_error: self.review_error.clone(),
            request_menu: self.request_menu.snapshot(),
            views: std::mem::take(&mut self.views),
            filters: self.filters.clone(),
            backlog: self.backlog.snapshot(),
            pulls: self.pulls.snapshot(),
            graph: std::mem::take(&mut self.graph),
            go: std::mem::take(&mut self.go),
            selected: self.selected.clone(),
            document: self.document.clone(),
            drawer: std::mem::take(&mut self.drawer),
            inbox: self.inbox.snapshot(),
            results: self.results.snapshot(),
            steps: self.steps.snapshot(),
            viewer: self.viewer.clone(),
            screenshot_mode: self.screenshot_mode,
            evidence: self.evidence.clone(),
            screen: self.screen,
            saved_board: self.saved_columns_view(),
            home: if self.saved_columns_view() {
                self.home.board_snapshot()
            } else {
                crate::home::Home::default()
            },
            desk: self.desk.clone(),
            divider: self.divider.clone(),
            strip: self.strip.clone(),
            selection: self.selection.snapshot(),
            live: self.live.clone(),
            terminals: self.terminals.clone(),
            builds: self.builds.clone(),
            allocation: self.allocation.clone(),
            chats: self.chats.clone(),
            wakes: self.wakes.clone(),
            connections: std::mem::take(&mut self.connections),
            limits: self.limits,
            limit_error: self.limit_error.clone(),
            checkins: self.checkins.snapshot(),
            scroll: self.scroll.copy(),
            update: self.update.snapshot(),
            revision: self.revision.clone(),
            ..Self::empty(None)
        };
        docket_platform::capture_with_renderer(
            renderer,
            snapshot,
            self.size,
            self.scale,
            |snapshot| {
                self.inbox.restore_exits(&mut snapshot.inbox);
                self.model = snapshot.model.take();
                if let (Some(model), Some(saved)) = (self.model.as_mut(), saved_theme) {
                    model.theme = saved;
                }
                self.scope = std::mem::replace(&mut snapshot.scope, crate::scope::Scope::Project);
                self.views = std::mem::take(&mut snapshot.views);
                self.drawer = std::mem::take(&mut snapshot.drawer);
                self.graph = std::mem::take(&mut snapshot.graph);
                self.go = std::mem::take(&mut snapshot.go);
                self.connections = std::mem::take(&mut snapshot.connections);
            },
        )
    }
}
