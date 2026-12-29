//! A cell-width layout. Untrusted text never shares an output path with terminal controls.
use super::{
    State, View,
    data::{Group, Item, Record},
    write,
};
use std::io::{self, Write};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
enum Ink {
    Plain,
    Muted,
    Bold,
    Accent,
    Focus,
    Warn,
}
impl Ink {
    const fn sgr(self) -> &'static str {
        match self {
            Self::Plain => "",
            Self::Muted => "\x1b[2m",
            Self::Bold => "\x1b[1m",
            Self::Accent => "\x1b[1;36m",
            Self::Focus => "\x1b[7m",
            Self::Warn => "\x1b[1;33m",
        }
    }
}

struct Line {
    text: String,
    ink: Ink,
}

struct Lines {
    lines: Vec<Line>,
    width: usize,
}
impl Lines {
    const fn new(width: usize) -> Self {
        Self {
            lines: Vec::new(),
            width,
        }
    }

    fn line(&mut self, text: &str, ink: Ink) {
        self.inset(text, ink, 0);
    }

    fn inset(&mut self, text: &str, ink: Ink, indent: usize) {
        let indent = indent.min(self.width.saturating_sub(1));
        let text = clean(text);
        for line in text
            .split('\n')
            .flat_map(|s| wrap(s, self.width.saturating_sub(indent)))
        {
            self.lines.push(Line {
                text: format!("{}{line}", " ".repeat(indent)),
                ink,
            });
        }
    }

    fn row_title(&mut self, marker: &str, title: &str, ink: Ink) {
        let text = clean(title).replace('\n', " ");
        let prefix = if self.width >= 4 { marker } else { "" };
        let available = self.width.saturating_sub(prefix.width());
        let title = if text.width() > available {
            let mut cells = 0_usize;
            let mut clipped = String::new();
            for glyph in text.graphemes(true) {
                cells = cells.saturating_add(glyph.width());
                if cells >= available {
                    break;
                }
                clipped.push_str(glyph);
            }
            clipped.push('…');
            clipped
        } else {
            text
        };
        self.lines.push(Line {
            text: format!("{prefix}{title}"),
            ink,
        });
    }

    fn blank(&mut self) {
        self.line("", Ink::Plain);
    }

    fn rule(&mut self) {
        self.line(&"─".repeat(self.width), Ink::Muted);
    }

    fn field<'a>(&mut self, label: &str, values: impl IntoIterator<Item = &'a str>) {
        let mut values = values.into_iter().peekable();
        if values.peek().is_some() {
            self.line(label, Ink::Bold);
            for value in values {
                self.line(value, Ink::Plain);
            }
            self.blank();
        }
    }
}

fn clean(text: &str) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\n' => Some(c),
            '\t' => Some(' '),
            // Remove directional controls as well as C0, DEL and C1. Keep joiners
            // used in ordinary text and emoji graphemes.
            '\u{061c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => None,
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0_usize;
    for word in text.split_word_bounds() {
        let word_width = word.width();
        if used.saturating_add(word_width) <= width {
            line.push_str(word);
            used = used.saturating_add(word_width);
            continue;
        }
        if !line.is_empty() {
            lines.push(line.trim_end().to_owned());
            line.clear();
            used = 0;
        }
        if word.chars().all(char::is_whitespace) {
            continue;
        }
        for glyph in word.graphemes(true) {
            let (glyph, glyph_width) = if glyph.width() > width {
                ("�", 1)
            } else {
                (glyph, glyph.width())
            };
            if used.saturating_add(glyph_width) > width {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            line.push_str(glyph);
            used = used.saturating_add(glyph_width);
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn context(body: &mut Lines, context: &docket_core::steps::Context) {
    body.field("Note", context.notes.iter().map(String::as_str));
    body.field("Warning", context.warnings.iter().map(String::as_str));
    body.field("Images", context.images.iter().map(String::as_str));
}

fn pull_fields(body: &mut Lines, p: &super::data::Details) {
    body.field("Pull request URL", [p.url.as_str()]);
    let head = p.head.as_str();
    if head.len() > body.width
        && let Some((left, right)) = head.split_at_checked(head.len().div_ceil(2))
    {
        body.field("Full head", [left, right]);
    } else {
        body.field("Full head", [head]);
    }
    body.field("Review reference", p.references.iter().map(String::as_str));
}

fn detail(body: &mut Lines, item: &Item, view: &View) {
    body.line(item.title(), Ink::Bold);
    body.line(&item.identity(), Ink::Muted);
    body.blank();
    // A refusal is the first thing seen, however long the item is.
    if let Some(banner) = view.banner.as_ref().filter(|_| !item.desktop_only()) {
        body.line(banner, Ink::Warn);
        body.blank();
    }
    match &item.record {
        Record::Question(q) => {
            body.line(&q.ask, Ink::Plain);
            body.blank();
            if item.desktop_only() {
                body.line("Review in Docket on desktop", Ink::Accent);
                body.line("Compare the pictured options there.", Ink::Plain);
                body.blank();
            } else {
                body.field("Choices", q.header.options.iter().map(String::as_str));
                body.field("Recommendation", q.header.recommendation.as_deref());
            }
            body.field("Evidence", q.evidence.iter().map(String::as_str));
        }
        Record::Step(s) => {
            body.field("Copy", s.copy.as_deref());
            if let Some(details) = &s.details {
                body.field("Machine", details.machine.as_deref());
                context(body, &details.context);
                for (n, action) in (1..).zip(&details.actions) {
                    body.field(&format!("Action {n}"), [action.action.as_str()]);
                    context(body, &action.context);
                    body.field("Run", action.run.as_deref());
                    body.field("Expected", [action.expect.as_str()]);
                }
                body.field("Report", details.report.as_deref());
            }
            body.field("Then", [s.then.as_str()]);
            body.field("Evidence", s.evidence.iter().map(String::as_str));
        }
        Record::Pull(p) => pull_fields(body, p),
    }
    if item.desktop_only() {
        return;
    }
    let keys = write::hints(item, &view.marks);
    if view.writable && !keys.is_empty() {
        body.line("Keys", Ink::Bold);
        for key in &keys {
            body.line(key, Ink::Plain);
        }
    } else if !view.writable {
        body.line("Owner access required", Ink::Warn);
        body.line("Open Docket on desktop to act.", Ink::Plain);
    }
}

fn compose(body: &mut Lines, item: &Item, view: &View) {
    body.line(item.title(), Ink::Bold);
    body.line(&item.identity(), Ink::Muted);
    body.blank();
    body.line(view.draft.map_or("Draft", write::Draft::label), Ink::Bold);
    if view.text.is_empty() {
        body.line("(empty)", Ink::Muted);
    } else {
        body.line(&view.text, Ink::Plain);
    }
    if let Some(banner) = &view.banner {
        body.blank();
        body.line(banner, Ink::Warn);
    }
}

fn review(body: &mut Lines, item: &Item, view: &View) {
    body.line(item.title(), Ink::Bold);
    body.line(&item.identity(), Ink::Muted);
    body.blank();
    if let Some(intent) = &view.intent {
        for (label, text) in intent.lines() {
            body.field(label, [text.as_str()]);
        }
    }
    if let Record::Pull(p) = &item.record {
        // The exact head the owner is approving, shown in full.
        pull_fields(body, p);
        body.line(
            "Approves only the head shown above. Nothing is merged.",
            Ink::Plain,
        );
    }
    body.line("Nothing is sent until you choose send.", Ink::Muted);
}

fn queue_body(body: &mut Lines, view: &View) -> usize {
    let snapshot = &view.snapshot;
    if snapshot.total_failure() {
        body.line("Couldn't read Docket", Ink::Warn);
        body.line("No sources could be checked.", Ink::Plain);
        return 0;
    }
    if snapshot.incomplete() {
        body.line("Some items couldn't be checked", Ink::Warn);
        for group in Group::ALL {
            body.line(
                &format!("{} · {}", group.label(), snapshot.health(group)),
                Ink::Plain,
            );
        }
        body.blank();
    }
    if snapshot.items.is_empty() {
        if snapshot.incomplete() {
            body.line("No waiting items confirmed", Ink::Bold);
        } else {
            body.line("Nothing needs you", Ink::Bold);
            body.line("All three groups checked.", Ink::Plain);
        }
        return 0;
    }
    let mut selected_end = 0;
    for group in Group::ALL {
        let mut items = snapshot
            .items
            .iter()
            .filter(|item| item.key.group == group)
            .peekable();
        if items.peek().is_none() {
            continue;
        }
        body.line(group.label(), Ink::Accent);
        for item in items {
            let selected = view.selected.as_ref() == Some(&item.key);
            let (marker, ink) = if selected {
                ("› ", Ink::Focus)
            } else {
                ("  ", Ink::Plain)
            };
            body.row_title(marker, item.title(), ink);
            let meta_ink = if selected { ink } else { Ink::Muted };
            body.inset(&item.identity(), meta_ink, 2);
            if item.desktop_only() {
                body.inset("Review in Docket on desktop", meta_ink, 2);
            }
            if selected {
                selected_end = body.lines.len();
            }
            body.blank();
        }
    }
    selected_end
}

fn paint(out: &mut impl Write, row: usize, pad: u16, width: usize, line: &Line) -> io::Result<()> {
    let row = row.saturating_add(1);
    let col = pad.saturating_add(1);
    let background = if matches!(line.ink, Ink::Focus) {
        width.saturating_sub(line.text.width())
    } else {
        0
    };
    write!(
        out,
        "\x1b[{row};{col}H{}{}{}\x1b[0m",
        line.ink.sgr(),
        line.text,
        " ".repeat(background)
    )
}

fn framed_footer(foot: Lines, frame: bool) -> Lines {
    if !frame || foot.lines.is_empty() {
        return foot;
    }
    let mut framed = Lines::new(foot.width);
    framed.rule();
    framed.blank();
    framed.lines.extend(foot.lines);
    framed.blank();
    framed
}

fn write_body(view: &View, head: &mut Lines, body: &mut Lines, foot: &mut Lines) {
    let Some(item) = view.selected_item() else {
        return;
    };
    let group = item.key.group.label();
    if view.state == State::Compose {
        head.line(&format!("{group} / Write"), Ink::Plain);
        compose(body, item, view);
        foot.line("Enter Review   Esc Cancel", Ink::Plain);
    } else {
        head.line(&format!("{group} / Review"), Ink::Plain);
        review(body, item, view);
        let label = view
            .intent
            .as_ref()
            .map_or("Send", write::Intent::send_label);
        let key = view.intent.as_ref().map_or('s', write::Intent::confirm_key);
        foot.line(&format!("{key} {label}   Esc Back"), Ink::Plain);
    }
}

pub(super) fn draw(
    out: &mut impl Write,
    view: &mut View,
    (cols, rows): (u16, u16),
) -> io::Result<()> {
    let pad: u16 = if cols >= 24 { 2 } else { 0 };
    let width = usize::from(cols.saturating_sub(pad.saturating_mul(2))).max(1);
    let height = usize::from(rows);
    let mut head = Lines::new(width);
    let mut body = Lines::new(width);
    let mut foot = Lines::new(width);
    if rows >= 12 {
        head.blank();
    }
    head.line("Docket Inbox", Ink::Bold);
    let mut selected_end = 0;
    match view.state {
        State::Loading => body.line("Checking Docket…", Ink::Accent),
        State::Queue => {
            let n = view.snapshot.items.len();
            if n != 0 {
                let count = if view.snapshot.incomplete() {
                    "confirmed"
                } else if n == 1 {
                    "item"
                } else {
                    "items"
                };
                head.line(&format!("Needs you · {n} {count}"), Ink::Plain);
            }
            if let Some(banner) = &view.banner {
                body.line(banner, Ink::Accent);
                body.blank();
            }
            selected_end = queue_body(&mut body, view);
            if n == 0 {
                foot.line("r Refresh", Ink::Plain);
            } else {
                foot.line("↑ ↓ Select   Enter Open   r Refresh", Ink::Plain);
            }
        }
        State::Detail => {
            if let Some(item) = view.selected_item() {
                head.line(
                    &format!("{} / Item details", item.key.group.label()),
                    Ink::Plain,
                );
                detail(&mut body, item, view);
            }
            foot.line("Esc Back   r Refresh", Ink::Plain);
        }
        State::Compose | State::Review => write_body(view, &mut head, &mut body, &mut foot),
        State::Saving => body.line("Saving…", Ink::Accent),
    }
    if rows >= 12 {
        head.rule();
        head.blank();
    }
    let footer = if rows >= 12 && !foot.lines.is_empty() {
        foot.lines.len().saturating_add(3)
    } else {
        foot.lines.len()
    };
    let mut capacity = height.saturating_sub(head.lines.len().saturating_add(footer));
    if view.state == State::Queue && view.snapshot.incomplete() && selected_end > capacity {
        // On a short screen, keep the warning visible even when scrolling down
        // into the groups. The full source readout is still at the top.
        head.line("Some items couldn't be checked", Ink::Warn);
        capacity = height.saturating_sub(head.lines.len().saturating_add(footer));
    }
    let offset = match view.state {
        State::Detail | State::Review => {
            if body.lines.len() > capacity {
                let before = foot.lines.len();
                foot = Lines::new(width);
                foot.line("Esc Back   ↑ ↓ Scroll   r Refresh", Ink::Plain);
                capacity = capacity.saturating_sub(foot.lines.len().saturating_sub(before));
            }
            view.detail_scroll = view
                .detail_scroll
                .min(body.lines.len().saturating_sub(capacity));
            view.detail_scroll
        }
        State::Queue => selected_end.saturating_sub(capacity),
        State::Loading | State::Compose | State::Saving => 0,
    };
    let foot = framed_footer(foot, rows >= 12);
    out.write_all(b"\x1b[2J")?;
    let body_top = head.lines.len();
    for (row, line) in head.lines.iter().take(height).enumerate() {
        paint(out, row, pad, width, line)?;
    }
    let footer_top = height.saturating_sub(foot.lines.len());
    for (row, line) in body
        .lines
        .iter()
        .skip(offset)
        .take(footer_top.saturating_sub(body_top))
        .enumerate()
    {
        paint(out, row.saturating_add(body_top), pad, width, line)?;
    }
    for (row, line) in foot.lines.iter().take(height).enumerate() {
        paint(out, row.saturating_add(footer_top), pad, width, line)?;
    }
    out.flush()
}
