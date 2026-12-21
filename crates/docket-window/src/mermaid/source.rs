use std::{ops::Range, sync::Arc};

use crate::markdown::Span;

/// Store the original fence text once. Index long code wells before opening the
/// disclosure so GPUI shapes only visible rows, even for a rejected diagram.
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::mermaid) struct Rows {
    pub(super) ranges: Vec<Range<usize>>,
    pub(super) widest: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Source {
    pub(super) text: Arc<str>,
    pub(super) rows: Option<Arc<Rows>>,
}

impl Source {
    pub(crate) fn new(spans: &[Span]) -> Self {
        const ROW_BYTES: usize = 512;
        let text = spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        let long = text.len() > 8 * 1024
            || text.lines().take(17).count() > 16
            || text.lines().any(|line| line.len() > ROW_BYTES);
        let rows = long.then(|| {
            let mut rows = Rows::default();
            let mut offset = 0usize;
            let mut widest = 0usize;
            for line in text.split_inclusive('\n') {
                let body = line.strip_suffix('\n').unwrap_or(line);
                let end = offset.saturating_add(body.len());
                loop {
                    let next = text.floor_char_boundary(offset.saturating_add(ROW_BYTES).min(end));
                    let width = next.saturating_sub(offset);
                    if width > widest {
                        widest = width;
                        rows.widest = rows.ranges.len();
                    }
                    rows.ranges.push(offset..next);
                    offset = next;
                    if next == end {
                        break;
                    }
                }
                offset = end.saturating_add(usize::from(line.ends_with('\n')));
            }
            Arc::new(rows)
        });
        Self {
            text: text.into(),
            rows,
        }
    }
}
