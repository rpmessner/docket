use crate::{
    markdown::{Block, Kind, Span},
    theme::Theme,
};
use gpui::{
    Div, FontStyle, FontWeight, StyledText, TextStyle, UnderlineStyle, div, prelude::*, px, rgb,
};

use crate::{Event, Shell};
use gpui::{AnyElement, InteractiveText};

pub(super) struct Prose<'a> {
    theme: Theme,
    shell: &'a Shell,
    cx: &'a Context<'a, Shell>,
    mono: &'static str,
    body: &'static str,
}
impl<'a> Prose<'a> {
    pub(super) fn new(theme: Theme, shell: &'a Shell, cx: &'a Context<'a, Shell>) -> Self {
        static FONTS: std::sync::OnceLock<(&str, &str)> = std::sync::OnceLock::new();
        let (mono, body) = FONTS.get_or_init(|| {
            let fonts = cx.text_system().all_font_names();
            let mono = [
                "JetBrainsMono Nerd Font",
                "JetBrains Mono",
                "DejaVu Sans Mono",
                "Liberation Mono",
                "Noto Sans Mono",
            ]
            .into_iter()
            .find(|name| fonts.iter().any(|f| f == name))
            .unwrap_or("monospace");
            // Prefer families with distinct regular, bold and italic faces.
            let body = ["Liberation Sans", "Noto Sans", "DejaVu Sans"]
                .into_iter()
                .find(|name| fonts.iter().any(|f| f == name))
                .unwrap_or(".SystemUIFont");
            (mono, body)
        });
        Self {
            theme,
            shell,
            cx,
            mono,
            body,
        }
    }
    fn prose(&self, id: String, spans: &[Span], bold: bool) -> AnyElement {
        let mut ranges = Vec::new();
        let mut links = Vec::new();
        let mut text = String::new();
        let mut runs = Vec::new();
        for span in spans {
            let start = text.len();
            text.push_str(&span.text);
            if !self.shell.screen.document()
                && let Some(url) = &span.style.link
                && let Some(ticket) = self.shell.ticket_id()
            {
                let prefix = format!("builds/{ticket}/");
                let path = url.strip_prefix("../").unwrap_or(url);
                let name = path.strip_prefix(&prefix).unwrap_or(url);
                if self.shell.drawer.documents.iter().any(|d| d == name) {
                    ranges.push(start..text.len());
                    links.push(name.to_owned());
                }
            }
            let mut run = TextStyle::default().to_run(span.text.len());
            run.font.family = self.body.into();
            run.color = rgb(if span.style.link.is_some() {
                self.theme.accent
            } else {
                self.theme.foreground
            })
            .into();
            if span.style.link.is_some() {
                run.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
            }
            if bold || span.style.bold {
                run.font.weight = FontWeight::BOLD;
            }
            if span.style.italic {
                run.font.style = FontStyle::Italic;
            }
            if span.style.code {
                run.font.family = self.mono.into();
                run.background_color = Some(rgb(self.theme.background).into());
            }
            runs.push(run);
        }
        let styled = StyledText::new(text).with_runs(runs);
        if links.is_empty() {
            return styled.into_any_element();
        }
        let shell = self.cx.weak_entity();
        InteractiveText::new(gpui::SharedString::from(id), styled)
            .on_click(ranges, move |i, _, cx| {
                if let Some(name) = links.get(i)
                    && let Some(s) = shell.upgrade()
                {
                    s.update(cx, |s, cx| {
                        s.activate(Event::OpenDocument, Some(name.clone()), cx);
                    });
                }
            })
            .into_any_element()
    }
    pub(super) fn block(&self, index: usize, block: &Block) -> Div {
        let indent = u8::try_from(block.depth)
            .unwrap_or(8)
            .min(8)
            .saturating_mul(16);
        let mut row = div()
            .flex()
            .w_full()
            .flex_none()
            .pl(px(f32::from(indent)))
            .gap_2()
            .py_1();
        if block.quoted {
            row = row.border_l_2().border_color(rgb(self.theme.accent)).pl_3();
        }
        if let Some(marker) = &block.marker {
            row = row.child(
                div()
                    .flex_none()
                    .text_color(rgb(self.theme.muted))
                    .child(marker.clone()),
            );
        }
        let area = div().min_w_0().flex_1();
        match &block.kind {
            Kind::Heading(level) => row.child(
                area.pt_1()
                    .text_size(px(if *level == 1 {
                        21.
                    } else if *level == 2 {
                        18.
                    } else {
                        15.
                    }))
                    .child(self.prose(format!("h{index}"), &block.spans, true)),
            ),
            Kind::Paragraph => {
                row.child(area.child(self.prose(format!("p{index}"), &block.spans, false)))
            }
            Kind::Rule => row.child(area.border_t_1().border_color(rgb(self.theme.border))),
            Kind::Code => {
                let code = block
                    .spans
                    .iter()
                    .map(|s| s.text.as_str())
                    .collect::<String>();
                row.child(
                    area.rounded_md()
                        .bg(rgb(self.theme.background))
                        .p_2()
                        .font_family(self.mono)
                        .child(code.trim_end_matches('\n').to_owned()),
                )
            }
            Kind::Table(rows) => {
                let mut table = area
                    .border_t_1()
                    .border_l_1()
                    .border_color(rgb(self.theme.border));
                for (n, cells) in rows.iter().enumerate() {
                    let mut line = div()
                        .flex()
                        .w_full()
                        .when(n == 0, |d| d.bg(rgb(self.theme.background)));
                    for (col, cell) in cells.iter().enumerate() {
                        line = line.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .p_1()
                                .border_b_1()
                                .border_r_1()
                                .border_color(rgb(self.theme.border))
                                .child(self.prose(format!("t{index}-{n}-{col}"), cell, n == 0)),
                        );
                    }
                    table = table.child(line);
                }
                row.child(table)
            }
        }
    }
}
