use super::{Batch, Kind, Node, literal_words, reads_shell_stdin};
use std::path::Path;

const OPAQUE_PIPE: &str =
    "docket cannot check the shell code coming from this pipe; use a literal shell command";

pub(super) fn check(
    commands: &[Node],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    for pair in commands.windows(2) {
        let [producer, consumer] = pair else {
            continue;
        };
        let Kind::Command { words, .. } = &consumer.kind else {
            continue;
        };
        let read = literal_words(words, cwd, depth, batch)?;
        if !read
            .split_first()
            .is_some_and(|(name, args)| reads_shell_stdin(name, args))
        {
            continue;
        }
        let Kind::Command {
            words, redirects, ..
        } = &producer.kind
        else {
            return Err(OPAQUE_PIPE.into());
        };
        if !redirects.is_empty() {
            return Err(OPAQUE_PIPE.into());
        }
        let printed = literal_words(words, cwd, depth, batch)?;
        let source = literal_output(&printed).ok_or(OPAQUE_PIPE)?;
        super::super::inline(&source, cwd, depth, batch)?;
    }
    Ok(())
}

fn literal_output(words: &[String]) -> Option<String> {
    let (command, args) = words.split_first()?;
    match command.as_str() {
        "echo" => {
            let args = if let [flag, args @ ..] = args
                && flag == "-n"
            {
                args
            } else {
                args
            };
            if args.first().is_some_and(|arg| arg.starts_with('-'))
                || args.iter().any(|arg| arg.contains('\\'))
            {
                return None;
            }
            Some(args.join(" "))
        }
        "printf" => {
            let args = if let [flag, args @ ..] = args
                && flag == "--"
            {
                args
            } else {
                args
            };
            let (format, values) = args.split_first()?;
            if format.starts_with('-') {
                return None;
            }
            let format = format.replace("\\n", "\n").replace("\\t", "\t");
            if format.contains('\\') {
                return None;
            }
            if !format.contains('%') {
                return Some(format);
            }
            if format == "%s\n" {
                return Some(values.join("\n"));
            }
            if format == "%s" {
                return Some(values.concat());
            }
            None
        }
        _ => None,
    }
}
