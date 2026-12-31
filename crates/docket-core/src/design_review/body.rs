use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(super) struct Body {
    pub tickets: Vec<Vec<String>>,
    pub designs: BTreeMap<String, Vec<String>>,
    pub specified: usize,
    pub changes: BTreeMap<String, Vec<String>>,
    pub captures: Vec<String>,
    pub rows: BTreeMap<String, Vec<[Cell; 2]>>,
    pub ambiguous: bool,
}
#[derive(Debug, Default)]
pub(super) struct Cell {
    text: String,
    pub images: Vec<String>,
    pub marked_new: bool,
}

/// A row may say which state it shows after the name: `ID/sidebar (List, wide)`.
fn change_name(cell: &str) -> &str {
    let cell = cell.trim();
    cell.strip_suffix(')')
        .and_then(|rest| rest.split_once(" ("))
        .map_or(cell, |(name, _)| name.trim_end())
}

impl Body {
    fn line(&mut self, section: &str, line: &str) {
        let Some((label, value)) = line.trim().split_once(':') else {
            return;
        };
        let value = value.trim();
        match (section, label) {
            ("Summary", "Tickets") => self.tickets.push(
                value
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect(),
            ),
            ("Summary", "Design") if value == "Specified: the owner described the look" => {
                self.specified = self.specified.saturating_add(1);
            }
            ("Summary", "Design") => {
                let (id, pick) = value.split_once(char::is_whitespace).unwrap_or((value, ""));
                self.designs
                    .entry(id.to_owned())
                    .or_default()
                    .push(pick.trim().into());
            }
            ("Summary", "Visual change") => {
                let (key, description) = value.split_once(':').unwrap_or((value, ""));
                self.changes
                    .entry(key.trim().into())
                    .or_default()
                    .push(description.trim().into());
            }
            ("Evidence", "Captured") => self.captures.push(value.into()),
            _ => (),
        }
    }

    pub(super) fn parse(source: &str) -> Result<Self, ()> {
        if source.len() > super::PULL_BODY_LIMIT {
            return Err(());
        }
        let mut body = Self::default();
        let mut section = String::new();
        let mut line = String::new();
        let mut cells = Vec::<Cell>::new();
        let mut table = false;
        let mut seen = std::collections::BTreeSet::new();
        let mut events = Parser::new_ext(
            source,
            Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
        )
        .into_offset_iter();
        while let Some((event, range)) = events.next() {
            if let Event::Start(
                tag @ (Tag::BlockQuote(_)
                | Tag::CodeBlock(_)
                | Tag::HtmlBlock
                | Tag::Strikethrough
                | Tag::Image { .. }),
            ) = &event
            {
                if let Tag::Image { dest_url, .. } = tag
                    && let Some(cell) = cells.last_mut()
                {
                    cell.images.push(dest_url.to_string());
                }
                let mut depth = 1usize;
                for (nested, _) in events.by_ref() {
                    if matches!(nested, Event::Start(_)) {
                        depth = depth.saturating_add(1);
                    }
                    if matches!(nested, Event::End(_)) {
                        depth = depth.saturating_sub(1);
                    }
                    if depth == 0 {
                        break;
                    }
                }
            } else if let Event::Code(s) = &event {
                // Inline code can format a value, but cannot introduce a declaration.
                if let Some(cell) = cells.last_mut() {
                    cell.text.push_str(s);
                } else if line.contains(':') {
                    line.push_str(s);
                } else {
                    line.push('\u{fffc}');
                }
            } else if let Event::Text(s) = event {
                if let Some(cell) = cells.last_mut() {
                    cell.text.push_str(&s);
                } else {
                    line.push_str(&s);
                }
            } else if let Event::End(TagEnd::Heading(level)) = event {
                section = if level == HeadingLevel::H2 {
                    line.trim().to_owned()
                } else {
                    String::new()
                };
                if matches!(section.as_str(), "Summary" | "Evidence")
                    && !seen.insert(section.clone())
                {
                    body.ambiguous = true;
                }
                line.clear();
            } else if matches!(
                event,
                Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph | TagEnd::Item)
            ) {
                body.line(&section, &line);
                line.clear();
            } else if matches!(event, Event::Start(Tag::TableCell)) {
                cells.push(Cell {
                    marked_new: source.get(range).is_some_and(|raw| raw.trim() == "new"),
                    ..Cell::default()
                });
            } else if matches!(event, Event::End(TagEnd::TableHead)) {
                table = section == "Evidence"
                    && cells
                        .iter()
                        .map(|c| c.text.trim())
                        .eq(["Change", "Before", "After"]);
                cells.clear();
            } else if matches!(event, Event::End(TagEnd::TableRow)) {
                if table
                    && let Ok([key, before, after]) =
                        <[Cell; 3]>::try_from(std::mem::take(&mut cells))
                {
                    body.rows
                        .entry(change_name(&key.text).into())
                        .or_default()
                        .push([before, after]);
                }
                cells.clear();
            }
        }
        Ok(body)
    }
}
