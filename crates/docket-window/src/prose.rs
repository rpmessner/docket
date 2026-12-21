use crate::{
    markdown::{Block, Kind, Span},
    theme::Theme,
};
use gpui::{
    Div, FontStyle, FontWeight, StyledText, TextStyle, UnderlineStyle, div, prelude::*, px, rgb,
};

use crate::Shell;
use docket_core::question::Question;
use std::{path::Path, sync::Arc};

fn destination(root: Option<&Path>, source: &str, url: &str) -> String {
    let Some(root) = root else { return url.into() };
    if source.is_empty() || url.contains("://") {
        return url.into();
    }
    let path = url
        .split(['#', '?'])
        .next()
        .unwrap_or(url)
        .replace("%20", " ");
    if path.is_empty() {
        return url.into();
    }
    if let Some(dir) = Path::new(source).parent() {
        let local = dir.join(&path);
        if root.join(&local).exists() {
            return local.display().to_string();
        }
        if dir == Path::new("tickets")
            && let Some(id) = Path::new(source).file_stem().and_then(|s| s.to_str())
        {
            let build = format!("builds/{id}/{path}");
            if root.join(&build).exists() {
                return build;
            }
        }
    }
    path
}
fn plain(root: Option<&Path>, source: &str, text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut result = Vec::new();
    let mut offset = 0usize;
    for token in text.split_inclusive(char::is_whitespace) {
        let name = token
            .trim()
            .trim_end_matches('.')
            .trim_matches(['`', '"', '\'', '(', ')', '[', ']', ',', ';', ':', '<', '>']);
        if (name.contains('/') || name.contains('.')) && !name.is_empty() {
            let dest = destination(root, source, name);
            if (name.starts_with("http://")
                || name.starts_with("https://")
                || root.is_some_and(|r| r.join(&dest).exists()))
                && let Some(i) = token.find(name)
            {
                let start = offset.saturating_add(i);
                result.push((start..start.saturating_add(name.len()), dest));
            }
        }
        offset = offset.saturating_add(token.len());
    }
    result
}
pub(super) fn step_links(step: &docket_core::steps::OwnerStep, root: Option<&Path>) -> Vec<String> {
    let mut links = Vec::new();
    for name in &step.evidence {
        if Some(name) != step.ticket.as_ref() && !links.contains(name) {
            links.push(name.clone());
        }
    }
    for (_, name) in plain(root, "", &step.instruction) {
        if !name.contains("://")
            && Path::new(&name)
                .components()
                .all(|p| matches!(p, std::path::Component::Normal(_)))
            && Some(&name) != step.ticket.as_ref()
            && !links.contains(&name)
            && root.is_some_and(|r| r.join(&name).is_file())
        {
            links.push(name);
        }
    }
    links
}
pub(super) fn question_links(q: &Question, root: Option<&Path>) -> Vec<String> {
    q.evidence
        .iter()
        .cloned()
        .chain(plain(root, "", &q.ask).into_iter().map(|(_, s)| s))
        .collect()
}
use gpui::{AnyElement, InteractiveText};

pub(super) struct Prose<'a> {
    theme: Theme,
    shell: &'a Shell,
    cx: &'a Context<'a, Shell>,
    mono: &'static str,
    body: &'static str,
    source: String,
    remote: bool,
    far: Option<(crate::machines::Source, crate::pulls::images::Description)>,
    step_document: bool,
    pane: crate::selection::Pane,
    question: Option<String>,
    siblings: Arc<[String]>,
}
impl<'a> Prose<'a> {
    pub(super) fn new(theme: Theme, shell: &'a Shell, cx: &'a Context<'a, Shell>) -> Self {
        let (mono, body) = crate::theme::prose_fonts(cx);
        Self {
            theme,
            shell,
            cx,
            mono,
            body,
            source: String::new(),
            remote: false,
            far: None,
            step_document: false,
            pane: crate::selection::Pane::Reader,
            question: None,
            siblings: Arc::default(),
        }
    }
    pub(super) fn pull(mut self) -> Self {
        self.remote = true;
        self.pane = crate::selection::Pane::PullCard;
        self
    }
    pub(super) fn far_pull(mut self, gallery: &crate::machines::Gallery) -> Self {
        self.far = Some((Arc::clone(&gallery.source), gallery.description()));
        self.remote = true;
        self.pane = crate::selection::Pane::Pulls;
        self
    }
    pub(super) fn document(mut self, source: &str, blocks: &[Block]) -> Self {
        self.source = source.into();
        let mut links = Vec::new();
        for block in blocks {
            let mut collect =
                |span: &Span| links.extend(self.targets(span).into_iter().map(|(_, s)| s));
            block.spans.iter().for_each(&mut collect);
            if let Kind::Table(rows) = &block.kind {
                rows.iter().flatten().flatten().for_each(collect);
            }
        }
        self.siblings = links.into();
        self
    }
    pub(super) fn step_document(mut self, step: bool) -> Self {
        self.step_document = step;
        if step {
            self.pane = crate::selection::Pane::Preview;
        }
        self
    }
    pub(super) fn question(mut self, id: Option<String>) -> Self {
        if id.is_some() {
            self.pane = crate::selection::Pane::Preview;
        }
        self.question = id;
        self
    }
    pub(super) fn ask(mut self, q: &Question) -> AnyElement {
        self.pane = crate::selection::Pane::Questions;
        self.question = Some(q.header.id.clone());
        self.siblings = question_links(q, self.shell.evidence_root(true)).into();
        self.prose(
            "ask".into(),
            &[Span {
                image: false,
                text: q.ask.clone(),
                style: crate::markdown::Style::default(),
            }],
            false,
        )
    }
    fn targets(&self, span: &Span) -> Vec<(std::ops::Range<usize>, String)> {
        // Far markdown must never dispatch a link into the local checkout.
        if self.far.is_some() {
            return Vec::new();
        }
        if self.remote {
            return span
                .style
                .link
                .iter()
                .filter(|url| url.starts_with("https://") && !url.contains(char::is_control))
                .map(|url| (0..span.text.len(), url.clone()))
                .collect();
        }
        let root = self
            .shell
            .evidence_root(self.step_document || self.question.is_some());
        if let Some(url) = &span.style.link {
            vec![(0..span.text.len(), destination(root, &self.source, url))]
        } else {
            plain(root, &self.source, &span.text)
        }
    }
    fn image(&self, key: String, span: &Span) -> Div {
        let url = span.style.link.as_deref().unwrap_or_default();
        if let Some((source, description)) = &self.far {
            Shell::picture_tile(
                description,
                format!("{}-{}-{key}", source.project, source.target),
                url,
                &span.text,
                self.theme,
                self.cx,
                Some(Arc::clone(source)),
            )
        } else {
            self.shell
                .screenshot(key, url, &span.text, self.theme, self.cx)
        }
    }
    fn prose(&self, id: String, spans: &[Span], bold: bool) -> AnyElement {
        if self.remote && spans.iter().any(|s| s.image) {
            let mut items = div().w_full().flex().flex_col().gap_1();
            for (i, group) in spans.chunk_by(|a, b| !a.image && !b.image).enumerate() {
                let key = format!("{id}-{i}");
                if let [span] = group
                    && span.image
                {
                    items = items.child(self.image(key, span));
                } else {
                    // An image gets its own row. Don't copy the Markdown soft break
                    // separating it from the preceding far pull text.
                    let group = match group {
                        [text @ .., last] if self.far.is_some() && last.text == " " => text,
                        _ => group,
                    };
                    if !group.is_empty() {
                        items = items.child(self.prose(key, group, bold));
                    }
                }
            }
            return items.into_any_element();
        }
        let mut ranges = Vec::new();
        let mut links = Vec::new();
        let mut text = String::new();
        let mut runs = Vec::new();
        for span in spans {
            let start = text.len();
            text.push_str(&span.text);
            let targets = self.targets(span);
            let mut run = TextStyle::default().to_run(span.text.len());
            run.font.family = self.body.into();
            run.color = rgb(self.theme.foreground).into();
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
            let mut pos = 0;
            for (range, name) in targets {
                if range.start > pos {
                    let mut part = run.clone();
                    part.len = range.start.saturating_sub(pos);
                    runs.push(part);
                }
                let mut link = run.clone();
                link.len = range.len();
                link.color = rgb(self.theme.accent).into();
                link.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
                runs.push(link);
                ranges.push(start.saturating_add(range.start)..start.saturating_add(range.end));
                links.push(name);
                pos = range.end;
            }
            if pos < span.text.len() {
                run.len = span.text.len().saturating_sub(pos);
                runs.push(run);
            }
        }
        if links.is_empty() {
            return self.styled(text, runs, std::convert::identity);
        }
        let shell = self.cx.weak_entity();
        let siblings = Arc::clone(&self.siblings);
        let question = self.question.clone();
        let step = self.step_document;
        self.styled(text, runs, move |styled| {
            InteractiveText::new(gpui::SharedString::from(id), styled).on_click(
                ranges,
                move |i, _, cx| {
                    if let Some(name) = links.get(i)
                        && let Some(s) = shell.upgrade()
                    {
                        s.update(cx, |s, cx| {
                            if step {
                                s.open_step_link(name);
                                cx.notify();
                                return;
                            }
                            let result = s.open_target(name, question.as_deref(), &siblings);
                            if let Some(id) = &question {
                                s.inbox.error = result.err().map(|e| (id.clone(), e));
                            } else {
                                s.evidence.error = result.err();
                            }
                            s.evidence.launch(cx);
                            cx.notify();
                        });
                    }
                },
            )
        })
    }
    pub(super) fn plain(&self, text: String) -> AnyElement {
        self.pane.plain(self.cx, text)
    }
    fn styled<E: Element>(
        &self,
        text: String,
        runs: Vec<gpui::TextRun>,
        wrap: impl FnOnce(StyledText) -> E + 'static,
    ) -> AnyElement {
        self.pane.styled(self.cx, text.into(), Some(runs), wrap)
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
            row = row.border_l_2().border_color(rgb(self.theme.muted)).pl_3();
        }
        if let Some(marker) = &block.marker {
            row = row.child(
                div()
                    .flex_none()
                    .text_color(rgb(self.theme.muted))
                    .child(self.plain(marker.clone())),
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
            Kind::Code | Kind::Diff => row.child(self.code(area, block)),
            Kind::Mermaid(source) => row.child(area.child(self.shell.mermaid.card(
                index,
                self.theme,
                &self.shell.scroll.drawer,
                self.cx,
                || source.view(index, self.mono, self.cx),
            ))),
            Kind::Table(rows) => row.child(self.table(area, index, rows)),
        }
    }

    fn code(&self, area: Div, block: &Block) -> Div {
        let code = block
            .spans
            .iter()
            .map(|s| s.text.as_str())
            .collect::<String>();
        let text = code.trim_end_matches('\n');
        let runs = text
            .split_inclusive('\n')
            .map(|line| {
                let mut run = TextStyle::default().to_run(line.len());
                run.font.family = self.mono.into();
                run.color = rgb(match (&block.kind, line.as_bytes().first()) {
                    (Kind::Diff, Some(sign @ (b'+' | b'-'))) => {
                        let [_, added, removed] = self.theme.colors;
                        let hue = if *sign == b'+' { added } else { removed };
                        run.background_color = Some(rgb(self.theme.wash(hue, 9)).into());
                        hue
                    }
                    (Kind::Diff, Some(b'@')) => self.theme.accent,
                    _ => self.theme.foreground,
                })
                .into();
                run
            })
            .collect();
        area.rounded_md()
            .map(crate::hit!("code block"))
            .bg(rgb(self.theme.well))
            .p_2()
            .font_family(self.mono)
            .child(self.styled(text.to_owned(), runs, std::convert::identity))
    }
    fn table(&self, area: Div, index: usize, rows: &[Vec<Vec<Span>>]) -> Div {
        let mut table = area
            .border_t_1()
            .border_l_1()
            .border_color(rgb(self.theme.border));
        let stacked = self.remote
            && self.shell.size.width < px(600.)
            && rows.iter().flatten().flatten().any(|s| s.image);
        for (n, cells) in rows.iter().enumerate() {
            if stacked && n == 0 && rows.len() > 1 {
                continue;
            }
            let mut line = div()
                .flex()
                .w_full()
                .when(stacked, Styled::flex_col)
                .when(n == 0, |d| d.bg(rgb(self.theme.background)));
            for (col, cell) in cells.iter().enumerate() {
                line = line.child(
                    div()
                        .when(!stacked, Styled::flex_1)
                        .when(stacked, Styled::w_full)
                        .min_w_0()
                        .p_1()
                        .border_b_1()
                        .border_r_1()
                        .border_color(rgb(self.theme.border))
                        .when(stacked && n > 0, |d| {
                            d.children(
                                rows.first()
                                    .and_then(|h| h.get(col))
                                    .map(|h| self.prose(format!("th{index}-{n}-{col}"), h, true)),
                            )
                        })
                        .child(self.prose(format!("t{index}-{n}-{col}"), cell, n == 0)),
                );
            }
            table = table.child(line);
        }
        table
    }
}
