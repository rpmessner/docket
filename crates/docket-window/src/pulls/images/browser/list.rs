use super::{Browser, ChangeRow, Shell, Slot, State as SlotState};
use crate::{
    kit,
    theme::{Icon, Theme},
    viewer::Viewer,
};
use gpui::{
    AnyElement, App, Bounds, Div, Pixels, Point, UniformListDecoration, WeakEntity, Window, div,
    img, prelude::*, px, rems, rgb,
};
use std::{collections::BTreeSet, ops::Range, sync::Arc};

docket_fsm::machine! {
    states { Browsing, Finding, Comparing }
    events { Find, Jump, Compare, Escape }
    effects { ShowFinder, HideFinder, ScrollTo, ShowComparison, CloseList, CloseComparison }
    refusals { Inapplicable }
    transitions {
        Browsing + Find => Finding / [ShowFinder];
        Finding + Find => Browsing / [HideFinder];
        Finding + Escape => Browsing / [HideFinder];
        Finding + Jump => Browsing / [HideFinder, ScrollTo];
        Browsing + Compare => Comparing / [ShowComparison];
        Finding + Compare => Comparing / [HideFinder, ShowComparison];
        Browsing + Escape => Browsing / [CloseList];
        Comparing + Escape => Browsing / [CloseComparison];
    }
    refuse {
        Comparing + Find => Inapplicable;
        Browsing | Comparing + Jump => Inapplicable;
        Comparing + Compare => Inapplicable;
    }
}

fn scrollbar(scroll: gpui::UniformListScrollHandle, t: Theme) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), w, _| {
            let handle = &scroll.0.borrow().base_handle;
            let max = u32::from(handle.max_offset().y);
            let height = u32::from(bounds.size.height);
            if max == 0 || height == 0 {
                return;
            }
            let extent = height
                .saturating_mul(height)
                .checked_div(height.saturating_add(max))
                .unwrap_or(0)
                .clamp(8.min(height), height);
            let offset = u32::from(handle.offset().y.abs()).min(max);
            let travel = height
                .saturating_sub(extent)
                .saturating_mul(offset)
                .checked_div(max)
                .unwrap_or(0);
            let top = [bounds.top(), Pixels::from(f64::from(travel))]
                .into_iter()
                .sum();
            let thumb = Bounds::new(
                gpui::point(bounds.left(), top),
                gpui::size(bounds.size.width, Pixels::from(f64::from(extent))),
            );
            w.paint_quad(gpui::fill(bounds, rgb(t.well)).corner_radii(px(2.)));
            w.paint_quad(gpui::fill(thumb, rgb(t.muted)).corner_radii(px(2.)));
        },
    )
    .absolute()
    .top_4()
    .bottom_0()
    .right_2()
    .w(px(4.))
}

const ROW_GUTTER: gpui::Rems = rems(1.);

struct Visible {
    shell: WeakEntity<Shell>,
    id: Arc<()>,
    rows: Arc<[ChangeRow]>,
}

impl UniformListDecoration for Visible {
    fn compute(
        &self,
        virtual_rows: Range<usize>,
        bounds: Bounds<Pixels>,
        offset: Point<Pixels>,
        row_height: Pixels,
        _: usize,
        w: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let shell = self.shell.clone();
        let id = Arc::clone(&self.id);
        let wanted: BTreeSet<_> = self
            .rows
            .get(virtual_rows.clone())
            .unwrap_or_default()
            .iter()
            .flat_map(ChangeRow::urls)
            .cloned()
            .collect();
        // GPUI includes any intersecting virtual row. With padding at the
        // bottom of each row, only the first can intersect by gutter alone.
        let remaining = offset.y.to_f64().rem_euclid(row_height.to_f64());
        let gutter = ROW_GUTTER.to_pixels(w.rem_size()).to_f64();
        let gutter_only = remaining > 0. && remaining <= gutter;
        let visible = if bounds.size.height <= Pixels::ZERO || virtual_rows.is_empty() {
            0..0
        } else {
            virtual_rows.start.saturating_add(usize::from(gutter_only))..virtual_rows.end
        };
        if shell.upgrade().is_some_and(|shell| {
            shell
                .read(cx)
                .pulls
                .picture_browser
                .as_ref()
                .is_some_and(|browser| browser.visible != visible || browser.wanted != wanted)
        }) {
            w.defer(cx, move |_, cx| {
                drop(shell.update(cx, |s, cx| s.want_pictures(&id, wanted, Some(visible), cx)));
            });
        }
        div().into_any_element()
    }
}

impl Shell {
    fn change_list_state(&self) -> Option<State> {
        let browser = self.pulls.picture_browser.as_ref()?;
        if self.viewer.as_ref().is_some_and(Viewer::is_stream) {
            Some(State::Comparing)
        } else if browser.finder.is_some() {
            Some(State::Finding)
        } else {
            Some(State::Browsing)
        }
    }

    pub(crate) fn pull_picture_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key != "escape" {
            return;
        }
        let Some(state) = self.change_list_state() else {
            return;
        };
        let Ok(next) = step(state, Event::Escape) else {
            return;
        };
        cx.stop_propagation();
        w.prevent_default();
        for effect in next.effects {
            match effect {
                Effect::CloseList => self.close_pull_picture_browser(w, cx),
                Effect::CloseComparison => self.viewer_input(crate::viewer::Event::Close, w, cx),
                Effect::HideFinder => self.close_change_finder(w, cx),
                Effect::ShowFinder | Effect::ScrollTo | Effect::ShowComparison => {}
            }
        }
    }

    pub(crate) fn pull_change_list(
        &mut self,
        t: Theme,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let browser = self.pulls.picture_browser.as_mut()?;
        if browser.rows.is_empty() {
            return None;
        }
        if let Some(focus) = browser.restore_row.take() {
            // GPUI removes unpainted focus handles when restoring a virtual list.
            w.defer(cx, move |w, cx| {
                if focus.is_rendered(w) {
                    focus.focus(w, cx);
                }
            });
        }
        let id = Arc::clone(&browser.id);
        let total = browser.rows.len();
        let list = gpui::uniform_list(
            "pull-change-rows",
            total,
            cx.processor(move |s, range: Range<usize>, _, cx| {
                range
                    .filter_map(|i| s.change_row(i, t, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&browser.scroll)
        .with_decoration(Visible {
            shell: cx.weak_entity(),
            id,
            rows: Arc::clone(&browser.rows),
        })
        .flex_1()
        .min_h_0();
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgb(t.background))
                .flex()
                .flex_col()
                .map(crate::hit!("Pull request changes"))
                .track_focus(&browser.focus)
                .on_key_down(kit::tab_key)
                .child(Self::change_header(browser, t, cx))
                .children(Self::change_targets(browser, t, cx))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .px_4()
                        .pt_4()
                        .pr_6()
                        .child(list)
                        .child(scrollbar(browser.scroll.clone(), t)),
                )
                .child(Self::change_footer(browser, t)),
        )
    }

    fn change_footer(browser: &Browser, t: Theme) -> Div {
        let total = browser.rows.len();
        let visible_states = browser
            .wanted
            .iter()
            .filter_map(|url| browser.slots.get(url))
            .map(Slot::state);
        let loading = visible_states
            .clone()
            .filter(|state| *state == SlotState::Loading)
            .count();
        let failed = visible_states
            .filter(|state| matches!(state, SlotState::Retryable | SlotState::Unavailable))
            .count();
        let label = if browser.visible.is_empty() {
            format!("{total} changes")
        } else {
            format!(
                "Showing {}–{} of {total}",
                browser.visible.start.saturating_add(1),
                browser.visible.end
            )
        };
        div()
            .flex()
            .flex_wrap()
            .justify_between()
            .px_4()
            .py_2()
            .gap_2()
            .border_t_1()
            .border_color(rgb(t.border))
            .text_sm()
            .text_color(rgb(t.muted))
            .map(crate::hit!(label.clone()))
            .child(label)
            .when(loading > 0 || failed > 0, |d| {
                d.child(
                    [
                        (failed > 0).then(|| format!("{failed} unavailable")),
                        (loading > 0).then(|| format!("{loading} loading")),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                )
            })
            .child("Esc Close")
    }

    fn change_header(browser: &Browser, t: Theme, cx: &Context<Self>) -> Div {
        let total = browser.rows.len();
        let pictures = browser.rows.iter().flat_map(ChangeRow::urls).count();
        let number = browser.card.url.rsplit('/').next().unwrap_or("");
        let noun = if total == 1 { "change" } else { "changes" };
        div()
            .flex()
            .justify_between()
            .items_center()
            .gap_2()
            .px_4()
            .py_3()
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .truncate()
                            .child(format!("Pictures · #{number}")),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(t.muted))
                            .child(format!("{total} {noun} · {pictures} pictures")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .child(
                        kit::secondary(
                            t,
                            "find-change",
                            "Find change".into(),
                            kit::State::from(browser.finder.is_some()),
                        )
                        .on_click(cx.listener(move |s, _, w, cx| s.toggle_change_finder(t, w, cx))),
                    )
                    .child(kit::icon_button(
                        t,
                        "close-change-list",
                        "Close",
                        Icon::Error,
                        32.,
                        kit::State::Rest,
                        cx.listener(|s, _, w, cx| s.close_pull_picture_browser(w, cx)),
                    )),
            )
    }

    fn change_row(&self, i: usize, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let browser = self.pulls.picture_browser.as_ref()?;
        let row = browser.rows.get(i)?;
        let label = format!("{:02}  {}", i.saturating_add(1), row.name);
        let (row_height, well_height, image_height) = if self.size.width < px(860.) {
            (px(226.), px(126.), px(118.))
        } else {
            (px(250.), px(148.), px(140.))
        };
        let preview = |side, url: Option<&str>| {
            let image = url.and_then(|url| self.browser_picture(url)).map(|image| {
                img(Arc::clone(image))
                    .w_full()
                    .h(image_height)
                    .flex_none()
                    .object_fit(gpui::ObjectFit::Contain)
            });
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().text_color(rgb(t.muted)).child(side))
                .child(
                    div()
                        .h(well_height)
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w_full()
                        .min_w_0()
                        .overflow_hidden()
                        .rounded(px(5.))
                        .bg(rgb(t.well))
                        .when(image.is_none(), |d| match url {
                            Some(url) => d.child(self.browser_status(url, t, cx)),
                            None => d.child(div().text_sm().text_color(rgb(t.muted)).child("New")),
                        })
                        .children(image),
                )
        };
        let action = if row.before.is_some() {
            "Open comparison"
        } else {
            "Open picture"
        };
        let open = kit::secondary(t, ("open-comparison", i), action.into(), kit::State::Rest)
            .map(crate::hit!(format!("{action} {}", i.saturating_add(1))))
            .flex_none()
            .text_sm()
            .h(px(30.))
            .when_some(
                browser.row_focus.as_ref().filter(|(row, _)| *row == i),
                |button, (_, focus)| button.track_focus(focus),
            )
            .on_click(cx.listener(move |s, _, w, cx| s.open_pull_comparison(i, w, cx)));
        Some(
            div().h(row_height).pb(ROW_GUTTER).child(
                div()
                    .size_full()
                    .rounded(px(9.))
                    .border_1()
                    .border_color(rgb(t.border))
                    .bg(rgb(t.surface))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .map(crate::hit!(label.clone()))
                                    .text_size(px(15.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(label),
                            )
                            .child(open),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .gap_4()
                            .child(preview("Before", row.before.as_deref()))
                            .child(preview("After", Some(&row.after))),
                    ),
            ),
        )
    }

    fn open_pull_comparison(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = self.change_list_state() else {
            return;
        };
        let Ok(next) = step(state, Event::Compare) else {
            return;
        };
        if next.effects.contains(&Effect::HideFinder) {
            self.close_change_finder(w, cx);
        }
        if !next.effects.contains(&Effect::ShowComparison) {
            return;
        }
        let Some(browser) = &mut self.pulls.picture_browser else {
            return;
        };
        let Some(row) = browser.rows.get(i) else {
            return;
        };
        let paths = row.urls().cloned().collect();
        let entries = vec![crate::paired::Entry::Pair {
            before: row.before.clone(),
            after: row.after.clone(),
            caption: row.name.clone(),
        }];
        match Viewer::stream(
            paths,
            entries,
            browser.local_root.clone(),
            Some((i, browser.rows.len())),
        ) {
            Ok(viewer) => self.viewer = Some(viewer),
            Err(error) => {
                self.evidence.error = Some(error);
                cx.notify();
                return;
            }
        }
        if browser.row_focus.as_ref().is_none_or(|(row, _)| *row != i) {
            browser.row_focus = Some((i, cx.focus_handle().tab_stop(true)));
        }
        cx.notify();
    }

    fn close_change_finder(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(browser) = &mut self.pulls.picture_browser {
            browser.finder = None;
            browser.focus.focus(w, cx);
            cx.notify();
        }
    }

    fn toggle_change_finder(&mut self, t: Theme, w: &mut Window, cx: &mut Context<Self>) {
        let Some(state) = self.change_list_state() else {
            return;
        };
        let Ok(next) = step(state, Event::Find) else {
            return;
        };
        if next.effects.contains(&Effect::HideFinder) {
            self.close_change_finder(w, cx);
        }
        if next.effects.contains(&Effect::ShowFinder)
            && let Some(browser) = &mut self.pulls.picture_browser
        {
            let edit = cx.new(|cx| {
                crate::editor::Editor::search_hinted(t, String::new(), "Find change", "", cx)
            });
            let focus = edit.read(cx).focus.clone();
            focus.focus(w, cx);
            cx.observe(&edit, |_, _, cx| cx.notify()).detach();
            browser.finder = Some(edit);
        }
        cx.notify();
    }

    fn change_targets(browser: &Browser, t: Theme, cx: &Context<Self>) -> Option<Div> {
        let search = browser.finder.as_ref()?;
        let query = search.read(cx).text.to_lowercase();
        let rows = browser
            .rows
            .iter()
            .enumerate()
            .filter(|(i, row)| {
                row.name.to_lowercase().contains(&query) || i.saturating_add(1).to_string() == query
            })
            .map(|(i, row)| {
                kit::secondary(
                    t,
                    ("jump-change", i),
                    format!("{} · {}", i.saturating_add(1), row.name),
                    kit::State::Rest,
                )
                .on_click(cx.listener(move |s, _, w, cx| {
                    let Some(state) = s.change_list_state() else {
                        return;
                    };
                    let Ok(next) = step(state, Event::Jump) else {
                        return;
                    };
                    if next.effects.contains(&Effect::HideFinder) {
                        s.close_change_finder(w, cx);
                    }
                    if next.effects.contains(&Effect::ScrollTo)
                        && let Some(browser) = &s.pulls.picture_browser
                    {
                        browser.scroll.scroll_to_item(i, gpui::ScrollStrategy::Top);
                        cx.notify();
                    }
                }))
            })
            .collect::<Vec<_>>();
        Some(
            div()
                .flex_none()
                .px_4()
                .py_2()
                .flex()
                .flex_col()
                .gap_2()
                .child(search.clone())
                .child(
                    div()
                        .id("change-targets")
                        .max_h(px(160.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .when(rows.is_empty(), |d| d.child("No matching changes"))
                        .children(rows),
                ),
        )
    }
}
