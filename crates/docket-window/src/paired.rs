//! Group only explicit Before / After rows. Fetching and URL policy stay in pulls.
pub(super) mod mode;

use pulldown_cmark::{Event as Mark, Options, Parser, Tag, TagEnd};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Entry {
    Single(String),
    Pair {
        before: Option<String>,
        after: String,
        caption: String,
    },
}

#[derive(Default)]
struct Cell {
    text: String,
    images: Vec<String>,
}

fn caption(cells: &[Cell]) -> String {
    cells
        .iter()
        .map(|c| c.text.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn row(out: &mut Vec<Entry>, cells: &[Cell], follow: bool) -> bool {
    let [left, right] = cells else { return false };
    if follow
        && left.images.is_empty()
        && right.images.is_empty()
        && let Some(Entry::Pair { caption: text, .. }) = out.last_mut()
    {
        let extra = caption(cells);
        if !extra.is_empty() {
            if !text.is_empty() {
                text.push_str(" · ");
            }
            text.push_str(&extra);
        }
        return true;
    }
    let [after] = right.images.as_slice() else {
        return false;
    };
    let (before, label) = match left.images.as_slice() {
        [url] if url != after => (Some(url.clone()), caption(cells)),
        [] if left.text.trim().eq_ignore_ascii_case("new") => (None, right.text.trim().to_owned()),
        _ => return false,
    };
    out.push(Entry::Pair {
        before,
        after: after.clone(),
        caption: label,
    });
    true
}

// GFM pads short rows and silently drops excess cells. Check the source too.
fn two_columns(line: &str) -> bool {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.matches('|').count() == 1 && !inner.contains("\\|")
}

fn before_after(cells: &[Cell]) -> bool {
    let [left, right] = cells else { return false };
    left.images.is_empty()
        && right.images.is_empty()
        && left.text.trim().eq_ignore_ascii_case("before")
        && right.text.trim().eq_ignore_ascii_case("after")
}

pub(super) fn entries(body: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut cells = Vec::<Cell>::new();
    let (mut table, mut valid, mut follow) = (false, false, false);
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let mut events = Parser::new_ext(body, options).into_offset_iter();
    while let Some((mark, range)) = events.next() {
        match mark {
            Mark::Start(Tag::TableHead) => {
                table = false;
                follow = false;
                valid = true;
            }
            Mark::Start(Tag::TableRow) => valid = table && body.get(range).is_some_and(two_columns),
            Mark::Start(Tag::TableCell) => cells.push(Cell::default()),
            Mark::Start(Tag::Image { dest_url, .. }) => {
                if let Some(cell) = cells.last_mut() {
                    cell.images.push(dest_url.into_string());
                } else {
                    out.push(Entry::Single(dest_url.into_string()));
                }
                events
                    .by_ref()
                    .take_while(|(e, _)| *e != Mark::End(TagEnd::Image))
                    .for_each(drop);
            }
            Mark::Text(text) => {
                if let Some(cell) = cells.last_mut() {
                    cell.text.push_str(&text);
                }
            }
            Mark::Html(_) | Mark::InlineHtml(_) | Mark::Code(_) => valid = false,
            Mark::End(end @ (TagEnd::TableHead | TagEnd::TableRow)) => {
                let header = end == TagEnd::TableHead;
                if header {
                    table = valid && before_after(&cells);
                }
                let paired = !header && valid && row(&mut out, &cells, follow);
                follow = paired && cells.iter().any(|c| !c.images.is_empty());
                if !paired {
                    out.extend(cells.drain(..).flat_map(|c| c.images).map(Entry::Single));
                }
                cells.clear();
            }
            Mark::Start(_)
            | Mark::End(_)
            | Mark::InlineMath(_)
            | Mark::DisplayMath(_)
            | Mark::FootnoteReference(_)
            | Mark::SoftBreak
            | Mark::HardBreak
            | Mark::Rule
            | Mark::TaskListMarker(_) => {}
        }
    }
    out
}

#[derive(Clone, Debug)]
pub(super) struct Change {
    pub first: usize,
    // None is unpaired; Some(first) is an explicit After-only (new) row.
    pub after: Option<usize>,
    pub caption: String,
}

// Bind by URL, not position in the body. A failed download must never shift
// the next screenshot into the missing half of a comparison.
pub(super) fn loaded(paths: &[String], entries: Vec<Entry>) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut urls = paths.iter().enumerate().peekable();
    for entry in entries {
        let Some(&(first, url)) = urls.peek() else {
            break;
        };
        match entry {
            Entry::Single(single) if &single == url => {
                changes.push(Change {
                    first,
                    after: None,
                    caption: String::new(),
                });
                urls.next();
            }
            Entry::Pair {
                before,
                after,
                caption,
            } if before.as_ref() == Some(url) => {
                urls.next();
                let partner = urls.next_if(|(_, next)| *next == &after).map(|(i, _)| i);
                changes.push(Change {
                    first,
                    after: partner,
                    caption,
                });
            }
            Entry::Pair {
                before,
                after,
                caption,
            } if &after == url => {
                urls.next();
                changes.push(Change {
                    first,
                    after: before.is_none().then_some(first),
                    caption,
                });
            }
            Entry::Single(_) | Entry::Pair { .. } => {}
        }
    }
    if urls.next().is_some() || !changes.iter().any(|c| c.after.is_some()) {
        changes.clear();
    }
    changes
}

#[cfg(test)]
mod tests;
