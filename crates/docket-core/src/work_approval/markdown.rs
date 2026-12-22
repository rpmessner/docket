//! The block subset used by ticket proposals. Keep list markers and paragraph
//! breaks for the card, but never interpret examples as proposal sections.
use super::Part;

#[derive(Default)]
pub(crate) enum Block {
    #[default]
    Text,
    Fence(String),
    Comment,
    Quote,
}

impl Block {
    pub(crate) fn visible(&mut self, raw: &str) -> Option<String> {
        let line = raw.trim_start();
        let indented = raw.starts_with("    ") || raw.trim_start_matches(' ').starts_with('\t');
        if let Self::Fence(marker) = self {
            if !indented
                && line
                    .strip_prefix(marker.as_str())
                    .is_some_and(|rest| rest.trim_end().chars().all(|c| marker.starts_with(c)))
            {
                *self = Self::Text;
            }
            return None;
        }
        if matches!(self, Self::Comment) {
            let (_, tail) = raw.split_once("-->")?;
            *self = Self::Text;
            return Some(self.without_comments(tail));
        }
        if line.is_empty() {
            *self = Self::Text;
            return Some(String::new());
        }
        if indented {
            return None;
        }
        if line.starts_with('>') {
            *self = Self::Quote;
            return None;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            let ch = line.chars().next()?;
            let marker: String = line.chars().take_while(|c| *c == ch).collect();
            if ch == '~' || !line.trim_start_matches(ch).contains(ch) {
                *self = Self::Fence(marker);
                return None;
            }
        }
        if matches!(self, Self::Quote) && !line.starts_with(['#', '-', '*', '+', '<']) {
            return None; // lazy continuation of a quoted paragraph
        }
        *self = Self::Text;
        Some(self.without_comments(raw))
    }

    fn without_comments(&mut self, mut rest: &str) -> String {
        let mut text = String::new();
        while let Some((before, comment)) = rest.split_once("<!--") {
            text.push_str(before);
            let Some((_, tail)) = comment.split_once("-->") else {
                *self = Self::Comment;
                return text;
            };
            rest = tail;
        }
        text.push_str(rest);
        text
    }
}

pub(super) fn collect(body: &str, parts: &mut [Part]) {
    let mut block = Block::default();
    let mut current: Option<&mut String> = None;
    let mut visual = false;
    let mut lines = body.lines().enumerate().peekable();
    while let Some((position, raw)) = lines.next() {
        // Preserve explicit quote markers only after the visual marker. Do not
        // silently discard an unquoted continuation or an example in that answer.
        let Some(text) = block.visible(raw) else {
            if visual
                && let Some(answer) = &mut current
                && answer.trim_start().starts_with("Specified\n")
            {
                answer.push_str(Block::default().without_comments(raw).trim_end());
                answer.push('\n');
            }
            continue;
        };
        // Only literal, flush-left template headings can start an answer.
        // Trimming indentation would promote headings inside list items.
        let line = raw.trim_end();
        if line == "## Notes" {
            break;
        }
        if line == line.trim_start() && matches!(line.split_whitespace().next(), Some("#" | "##")) {
            visual = line == super::VISUAL;
            current = parts
                .iter_mut()
                .find(|part| part.heading == line)
                .and_then(|part| {
                    part.entries.push((position, String::new()));
                    part.entries.last_mut().map(|(_, answer)| answer)
                });
        } else if !text.trim().is_empty()
            && !["- ", "* ", "+ "]
                .iter()
                .any(|marker| line.starts_with(marker))
            && lines.peek().is_some_and(|(_, next)| is_underline(next))
        {
            current = None;
        } else if let Some(answer) = &mut current {
            answer.push_str(text.trim_end());
            answer.push('\n');
        }
    }
}

fn is_underline(line: &str) -> bool {
    let line = line.trim_end();
    !line.is_empty() && (line.chars().all(|c| c == '=') || line.chars().all(|c| c == '-'))
}

pub(super) fn has_prose(answer: &str, prompt: &str) -> bool {
    let mut lines = answer
        .lines()
        .map(|line| line.trim_matches([' ', '\t', '-', '+', '*', '_', '`', '~']))
        .filter(|line| {
            if line.starts_with('[') && line.contains("]:") {
                return false;
            }
            line.chars().any(char::is_alphanumeric)
                && !bare_link(line)
                && !line.split_whitespace().all(bare_link)
        });
    let Some(first) = lines.next() else {
        return false;
    };
    lines.next().is_some() || (!matches!(first, "TODO" | "TBD") && first != prompt)
}

fn bare_link(word: &str) -> bool {
    let target = word.trim_start_matches(['<', '[', '!']);
    (!word.contains(char::is_whitespace)
        && (target.starts_with("https://")
            || target.starts_with("http://")
            || target.starts_with("www.")))
        || (word.starts_with('[') && word.contains("](") && word.ends_with(')'))
}
