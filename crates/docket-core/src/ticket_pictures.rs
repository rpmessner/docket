//! Ticket pictures are an ordered list in Markdown, not files in ticket history.
use crate::{
    Repository, Ticket, TicketType,
    evidence::{self, Source},
    forge,
    work_approval::{Visual, markdown::Block},
};
use std::{
    fs::File,
    io::{self, Read as _, Seek as _},
    ops::Range,
    path::Path,
    time::Duration,
};

const HEADING: &str = "## Pictures";

#[derive(Default)]
struct Sections<'a> {
    pictures: Option<Range<usize>>,
    refs: Vec<&'a str>,
    notes: Option<usize>,
    prose_path: bool,
    malformed: bool,
}

fn scan(body: &str) -> Sections<'_> {
    let mut found = Sections::default();
    let mut markdown = Block::default();
    let mut active = None;
    let mut offset = 0_usize;
    for raw in body.split_inclusive('\n') {
        let start = offset;
        offset = offset.saturating_add(raw.len());
        let line = raw.trim_end();
        let Some(visible) = markdown.visible(line) else {
            found.malformed |= active.is_some();
            continue;
        };
        let heading = matches!(line.split_once(' '), Some(("#" | "##", _))) && line == visible;
        if heading {
            if let Some(begin) = active.take() {
                found.pictures = Some(begin..start);
            }
            if line == "## Notes" {
                found.notes = Some(start);
                break;
            }
            if line == HEADING {
                found.malformed |= found.pictures.is_some();
                active = Some(start);
            }
        } else if active.is_some() {
            if let Some(reference) = line.strip_prefix("- ").filter(|_| line == visible) {
                found.malformed |= reference.is_empty()
                    || reference.contains(char::is_whitespace)
                    || reference.contains(char::is_control);
                found.refs.push(reference);
            } else {
                found.malformed |= !line.is_empty();
            }
        } else {
            found.prose_path |= visible.split_whitespace().any(|word| {
                let word = word
                    .trim_matches(['`', '\'', '"', '<', '>', '(', ')', '[', ']', ',', '.', ';']);
                evidence::valid_local_path(word) || forge::image_repo(word).is_some()
            });
        }
    }
    if let Some(begin) = active {
        found.pictures = Some(begin..offset);
    }
    found
}

/// Read only a single unambiguous Pictures list before Notes. Prose never supplies references.
#[must_use]
pub fn references(ticket: &Ticket) -> Vec<&str> {
    let list = scan(&ticket.body);
    if list.malformed {
        Vec::new()
    } else {
        list.refs
    }
}

#[must_use]
pub fn names_picture_in_prose(ticket: &Ticket) -> bool {
    scan(&ticket.body).prose_path
}

#[must_use]
pub const fn is_visual_bug(ticket: &Ticket, visual: Option<&Visual>) -> bool {
    matches!(ticket.ticket_type, TicketType::Bug)
        && matches!(visual, Some(Visual::Yes | Visual::Specified(_)))
}

#[derive(Debug)]
pub enum Attachment {
    Local(File),
    PrAssets,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

/// Check the project's question-evidence source and keep local files out of Git.
///
/// # Errors
/// Refuses a reference from the wrong source and missing or invalid local PNG evidence.
pub fn attachment(root: &Path, reference: &str) -> io::Result<Attachment> {
    let root = Repository::main_checkout(root).map_err(io::Error::other)?;
    match Source::for_repo(&root) {
        Source::Local => open_local(&root, reference).map(Attachment::Local),
        Source::PrAssets => {
            let slug = forge::image_repo(reference).ok_or_else(|| {
                invalid("Use a same-project pr-assets PNG URL pinned to a full commit.")
            })?;
            let origin = crate::question::Questions::origin(&root).map_err(|_invalid_origin| {
                invalid("Pictures need one GitHub origin for pinned pr-assets URLs.")
            })?;
            if !origin.slug().eq_ignore_ascii_case(slug) {
                return Err(invalid(
                    "The pr-assets PNG must match the project's GitHub origin.",
                ));
            }
            Ok(Attachment::PrAssets)
        }
    }
}

/// Open ignored local PNG evidence, without following symlinks or accepting other file types.
///
/// # Errors
/// Refuses paths that escape the checkout, files Git does not ignore and invalid PNG signatures.
fn open_local(root: &Path, reference: &str) -> io::Result<File> {
    let mut file = evidence::open_local(root, reference).map_err(|_unreadable| {
        invalid("Use a readable relative PNG in the host checkout's git-ignored evidence.")
    })?;
    let mut git = Repository::checkout_git(root);
    git.args(["check-ignore", "--quiet", "--", reference]);
    if !docket_platform::checkout::run(root, None, Duration::from_secs(3), 65536, git)
        .is_ok_and(|output| output.status.success())
    {
        return Err(invalid("Local pictures must be ignored by Git."));
    }
    let mut signature = [0; 8];
    if file.read_exact(&mut signature).is_err() || signature != *b"\x89PNG\r\n\x1a\n" {
        return Err(invalid("Local evidence must be a PNG."));
    }
    file.rewind()?;
    Ok(file)
}

/// Validate the explicitly provided references and append them before Notes.
/// Duplicate references are kept only at their first position.
///
/// # Errors
/// Leaves the ticket unchanged if any reference or the existing list is invalid.
pub fn append(root: &Path, ticket: &mut Ticket, pictures: &[&str]) -> io::Result<()> {
    if pictures.is_empty() {
        return Ok(());
    }
    let found = scan(&ticket.body);
    if found.malformed {
        return Err(invalid(
            "Keep one ## Pictures section with only '- REF' lines.",
        ));
    }
    let mut refs = found.refs;
    for reference in pictures {
        attachment(root, reference)
            .map_err(|error| invalid(format!("Invalid --picture {reference:?}: {error}")))?;
        if !refs.contains(reference) {
            refs.push(reference);
        }
    }
    let insertion = found.notes.unwrap_or(ticket.body.len());
    let range = found.pictures.unwrap_or(insertion..insertion);
    let (before, tail) = ticket.body.split_at(range.start);
    let (_, after) = tail.split_at(range.len());
    let mut body = before.trim_end().to_owned();
    if !body.is_empty() {
        body.push_str("\n\n");
    }
    body.push_str("## Pictures\n");
    for reference in &refs {
        body.push_str("- ");
        body.push_str(reference);
        body.push('\n');
    }
    if !after.is_empty() {
        body.push('\n');
        body.push_str(after);
    }
    if scan(&body).refs != refs {
        return Err(invalid(
            "Close the Markdown block before attaching pictures.",
        ));
    }
    ticket.body = body;
    Ok(())
}
