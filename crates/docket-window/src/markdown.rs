use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Style {
    pub bold: bool,
    pub italic: bool,
    pub link: Option<String>,
    pub code: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Span {
    pub image: bool,
    pub text: String,
    pub style: Style,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
    #[default]
    Paragraph,
    Heading(u8),
    Code,
    Mermaid(crate::mermaid::Source),
    Diff,
    Rule,
    Table(Vec<Vec<Vec<Span>>>),
}
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Block {
    pub kind: Kind,
    pub spans: Vec<Span>,
    pub quoted: bool,
    pub depth: usize,
    pub marker: Option<String>,
}

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    current: Block,
    lists: Vec<Option<u64>>,
    quotes: usize,
    style: Style,
    parents: Vec<Style>,
    images: Vec<usize>,
    diagrams: bool,
}
impl Reader {
    fn flush(&mut self) {
        if self.current.spans.is_empty()
            && self.current.kind == Kind::Paragraph
            && self.current.marker.is_none()
        {
            return;
        }
        let mut block = std::mem::take(&mut self.current);
        if let Kind::Mermaid(source) = &mut block.kind {
            *source = crate::mermaid::Source::new(&block.spans);
            block.spans.clear();
        }
        block.quoted = self.quotes > 0;
        block.depth = self.lists.len().saturating_sub(1);
        self.blocks.push(block);
    }
    fn start(&mut self, tag: &Tag<'_>) {
        use pulldown_cmark::HeadingLevel::{H1, H2, H3, H4, H5, H6};
        match tag {
            Tag::Heading { level, .. } => {
                self.current.kind = Kind::Heading(match level {
                    H1 => 1,
                    H2 => 2,
                    H3 | H4 | H5 | H6 => 3,
                });
            }
            Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(lang))
                if lang.split_whitespace().next() == Some("diff") =>
            {
                self.current.kind = Kind::Diff;
            }
            Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(lang))
                if self.diagrams && lang.split_whitespace().next() == Some("mermaid") =>
            {
                self.current.kind = Kind::Mermaid(crate::mermaid::Source::default());
            }
            Tag::CodeBlock(_) => self.current.kind = Kind::Code,
            Tag::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_add(1);
            }
            Tag::List(start) => {
                self.flush();
                self.lists.push(*start);
            }
            Tag::Item => {
                self.current.marker = Some(if let Some(Some(n)) = self.lists.last_mut() {
                    let mark = format!("{n}.");
                    *n = n.saturating_add(1);
                    mark
                } else {
                    "•".into()
                });
            }
            Tag::Strong | Tag::Emphasis | Tag::Link { .. } | Tag::Image { .. } => {
                self.parents.push(self.style.clone());
                if matches!(tag, Tag::Image { .. }) {
                    self.images.push(self.current.spans.len());
                }
                self.style.bold |= matches!(tag, Tag::Strong);
                self.style.italic |= matches!(tag, Tag::Emphasis);
                if let Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } = tag {
                    self.style.link = Some(dest_url.to_string());
                }
            }
            Tag::Table(_) => self.current.kind = Kind::Table(Vec::new()),
            Tag::TableHead | Tag::TableRow => {
                if let Kind::Table(rows) = &mut self.current.kind {
                    rows.push(Vec::new());
                }
            }
            Tag::TableCell
            | Tag::Paragraph
            | Tag::HtmlBlock
            | Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
            | Tag::MetadataBlock(_) => (),
        }
    }
    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Strong | TagEnd::Emphasis | TagEnd::Link | TagEnd::Image => {
                if tag == TagEnd::Image
                    && let Some(start) = self.images.pop()
                {
                    let mut text = self
                        .current
                        .spans
                        .drain(start..)
                        .map(|s| s.text)
                        .collect::<String>();
                    if text.is_empty() {
                        text = self.style.link.clone().unwrap_or_default();
                    }
                    self.current.spans.push(Span {
                        image: true,
                        text,
                        style: self.style.clone(),
                    });
                }
                self.style = self.parents.pop().unwrap_or_default();
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::TableCell => {
                if let Kind::Table(rows) = &mut self.current.kind
                    && let Some(row) = rows.last_mut()
                {
                    row.push(std::mem::take(&mut self.current.spans));
                }
            }
            TagEnd::Table
            | TagEnd::Item
            | TagEnd::Heading(_)
            | TagEnd::CodeBlock
            | TagEnd::Paragraph
            | TagEnd::HtmlBlock => self.flush(),
            TagEnd::TableHead
            | TagEnd::TableRow
            | TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::MetadataBlock(_) => (),
        }
    }
}

pub(super) fn parse(source: &str) -> Vec<Block> {
    parse_with_diagrams(source, false)
}

pub(super) fn document(source: &str) -> Vec<Block> {
    parse_with_diagrams(source, true)
}

fn parse_with_diagrams(source: &str, diagrams: bool) -> Vec<Block> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let mut events = Parser::new_ext(source, options);
    let mut reader = Reader {
        diagrams,
        ..Reader::default()
    };
    while let Some(event) = events.next() {
        let mut style = reader.style.clone();
        let text = match event {
            Event::Start(Tag::MetadataBlock(_)) => {
                events
                    .by_ref()
                    .take_while(|e| !matches!(e, Event::End(TagEnd::MetadataBlock(_))))
                    .for_each(drop);
                continue;
            }
            Event::Start(tag) => {
                reader.start(&tag);
                continue;
            }
            Event::End(tag) => {
                reader.end(tag);
                continue;
            }
            Event::TaskListMarker(done) => {
                reader.current.marker = Some(if done { "☑" } else { "☐" }.into());
                continue;
            }
            Event::Rule => {
                reader.current.kind = Kind::Rule;
                reader.flush();
                continue;
            }
            Event::Text(s)
            | Event::Html(s)
            | Event::InlineHtml(s)
            | Event::DisplayMath(s)
            | Event::InlineMath(s)
            | Event::FootnoteReference(s) => s.into_string(),
            Event::Code(s) => {
                style.code = true;
                s.into_string()
            }
            Event::SoftBreak => " ".into(),
            Event::HardBreak => "\n".into(),
        };
        reader.current.spans.push(Span {
            text,
            style,
            image: false,
        });
    }
    reader.flush();
    reader.blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pull_images_and_fences() {
        let blocks = parse(
            "## Evidence\n\nBefore | After\n---|---\n![old *row*](https://raw.githubusercontent.com/a) | ![](https://github.com/user-attachments/assets/b)\n\n```diff\n-old\n+new\n```\n\n```mermaid\ngraph TD\n```",
        );
        let [heading, table, diff, mermaid] = blocks.as_slice() else {
            panic!("{blocks:?}")
        };
        assert_eq!(heading.kind, Kind::Heading(2));
        let Kind::Table(rows) = &table.kind else {
            panic!("table")
        };
        let [before, after] = rows.last().expect("pair").as_slice() else {
            panic!("pair")
        };
        assert!(before.first().expect("old").image);
        assert_eq!(before.first().expect("old").text, "old row");
        assert!(after.first().expect("new").image);
        assert_ne!(diff.kind, mermaid.kind);
        assert_eq!(mermaid.kind, Kind::Code);
    }
    #[test]
    fn prose() {
        let blocks = parse(
            "---\ntitle: hidden\n---\n# One\n## Two\n### Three\n**b***i* `code` [link](url)\n\n---\n",
        );
        let [one, two, three, p, rule] = blocks.as_slice() else {
            panic!("{blocks:?}")
        };
        assert_eq!(
            [&one.kind, &two.kind, &three.kind],
            [&Kind::Heading(1), &Kind::Heading(2), &Kind::Heading(3)]
        );
        assert_eq!(p.kind, Kind::Paragraph);
        assert!(p.spans.iter().any(|s| s.style.bold && s.text == "b"));
        assert!(p.spans.iter().any(|s| s.style.italic && s.text == "i"));
        assert!(p.spans.iter().any(|s| s.style.code && s.text == "code"));
        assert!(
            p.spans
                .iter()
                .any(|s| s.style.link.as_deref() == Some("url") && s.text == "link")
        );
        assert_eq!(rule.kind, Kind::Rule);
    }
    #[test]
    fn nested_lists_and_tasks() {
        let blocks = parse("3. start\n   - nested\n4. end\n\n- [x] yes\n- [ ] no");
        assert_eq!(
            blocks
                .iter()
                .map(|b| (b.depth, b.marker.as_deref()))
                .collect::<Vec<_>>(),
            [
                (0, Some("3.")),
                (1, Some("•")),
                (0, Some("4.")),
                (0, Some("☑")),
                (0, Some("☐"))
            ]
        );
    }
    #[test]
    fn quote_code_table_and_fallback() {
        let blocks =
            parse("> quote\n\n```rs\nx();\n```\n\n|a|b|\n|-|-|\n|1|2|\n\n<custom>hello</custom>");
        let [quote, code, table, html] = blocks.as_slice() else {
            panic!("{blocks:?}")
        };
        assert!(quote.quoted);
        assert_eq!(code.kind, Kind::Code);
        assert_eq!(code.spans.first().expect("code").text, "x();\n");
        let Kind::Table(rows) = &table.kind else {
            panic!("missing table")
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.last().expect("row").len(), 2);
        assert!(html.spans.iter().any(|s| s.text.contains("hello")));
    }
}
