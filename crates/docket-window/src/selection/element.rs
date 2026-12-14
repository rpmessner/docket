//! Register in layout order, then attach hitboxes only for painted blocks.
//! Delegate layout unchanged, including `InteractiveText`'s link hit testing.
use super::{Pane, Shell};
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, GlobalElementId, Hitbox,
    InspectorElementId, IntoElement, LayoutId, Pixels, RenderOnce, TextLayout, Window,
};

#[derive(IntoElement)]
pub(super) struct Deferred(pub Box<dyn FnOnce(&mut App) -> AnyElement>);
impl RenderOnce for Deferred {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(cx)
    }
}
pub(super) struct Selectable<E> {
    pub inner: E,
    pub shell: Entity<Shell>,
    pub pane: Pane,
    pub index: usize,
    pub layout: TextLayout,
}
impl<E: Element> Element for Selectable<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = (E::PrepaintState, Hitbox);
    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }
    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector, w, cx)
    }
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request: &mut Self::RequestLayoutState,
        w: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let hit = w.insert_hitbox(bounds, gpui::HitboxBehavior::Normal);
        (
            self.inner.prepaint(id, inspector, bounds, request, w, cx),
            hit,
        )
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request: &mut Self::RequestLayoutState,
        paint: &mut Self::PrepaintState,
        w: &mut Window,
        cx: &mut App,
    ) {
        self.shell.update(cx, |s, _| {
            if let Some(b) = s
                .selection
                .blocks
                .get_mut(&self.pane)
                .and_then(|v| v.get_mut(&self.index))
            {
                b.hit = Some(paint.1.id);
            }
        });
        #[cfg(test)]
        cx.default_global::<crate::input_tests::TextTargets>()
            .0
            .insert(self.layout.text(), self.layout.clone());
        if self.layout.len() > 0 {
            w.set_cursor_style(gpui::CursorStyle::IBeam, &paint.1);
        }
        self.inner
            .paint(id, inspector, bounds, request, &mut paint.0, w, cx);
    }
}
