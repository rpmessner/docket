use super::{deny_new_python_at, paths, python_suffix, resolve_ancestor};
use std::path::{Path, PathBuf};

const EXPLICIT_MOVE: &str =
    "use explicit git mv paths so docket can check the destinations for new .py files";

pub(super) fn check(cwd: &Path, root: &Path, args: &[&str]) -> Result<bool, String> {
    let mut operands = Vec::new();
    let mut dry_run = false;
    let mut positional = false;
    for arg in args {
        match *arg {
            path if positional => operands.push(path),
            "--" => positional = true,
            "--dry-run" => dry_run = true,
            "--no-dry-run" => dry_run = false,
            "--force" | "--no-force" | "--verbose" | "--no-verbose" | "--sparse"
            | "--no-sparse" => {}
            flags if flags.starts_with('-') && flags.len() > 1 => {
                if !flags.bytes().skip(1).all(|byte| b"fknv".contains(&byte)) {
                    return Err(EXPLICIT_MOVE.into());
                }
                dry_run |= flags.contains('n');
            }
            path => operands.push(path),
        }
    }
    if dry_run {
        return Ok(false);
    }
    if operands
        .iter()
        .any(|path| path.starts_with('~') || path.contains(['*', '?', '[']))
    {
        return Err(EXPLICIT_MOVE.into());
    }
    let Some((destination, sources)) = operands.split_last() else {
        return Ok(false);
    };
    if sources.is_empty() {
        return Ok(false);
    }
    let destination = cwd.join(destination);
    let into_dir = destination
        .symlink_metadata()
        .is_ok_and(|meta| meta.is_dir());
    for source in sources {
        let source = index_name(root, &cwd.join(source))?;
        let name = source
            .file_name()
            .ok_or("could not resolve the name of a git mv source")?;
        let output = if into_dir {
            destination.join(name)
        } else {
            destination.clone()
        };
        let output = index_name(root, &output)?;
        if root
            .join(&source)
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_dir())
        {
            check_directory(root, &source, &output)?;
        } else if python_suffix(output.as_os_str().as_encoded_bytes()) {
            deny_new_python_at(root, &output)?;
        }
    }
    Ok(true)
}

fn index_name(root: &Path, path: &Path) -> Result<PathBuf, String> {
    // Git records the destination name, not the target of a symlink at that name.
    let parent = path
        .parent()
        .ok_or("git mv path must have a parent directory")?;
    let name = path
        .file_name()
        .ok_or("git mv path must have a file name")?;
    let parent = resolve_ancestor(parent)?;
    let relative = parent
        .strip_prefix(root)
        .map_err(|err| format!("git mv path is outside the checkout: {err}"))?;
    Ok(relative.join(name))
}

fn check_directory(root: &Path, source: &Path, destination: &Path) -> Result<(), String> {
    let spec = source
        .to_str()
        .ok_or("git mv source path is not valid UTF-8")?;
    let scripts = paths(
        root,
        &[
            "--literal-pathspecs",
            "ls-files",
            "--cached",
            "--full-name",
            "-z",
            "--",
            spec,
        ],
    )?;
    for path in scripts {
        let suffix = Path::new(&path)
            .strip_prefix(source)
            .map_err(|err| format!("cannot resolve git mv destination: {err}"))?;
        deny_new_python_at(root, &destination.join(suffix))?;
    }
    Ok(())
}
