use super::{deny_new_python_at, git, python_suffix};
use std::path::Path;

#[derive(Default)]
struct Patch<'a> {
    files: Vec<&'a str>,
    read_options: Vec<String>,
    indexed: bool,
    read_only: bool,
    also_apply: bool,
}

pub(super) fn check(cwd: &Path, root: &Path, args: &[&str]) -> Result<bool, String> {
    let plan = parse(args)?;
    if !plan.indexed || (plan.read_only && !plan.also_apply) {
        return Ok(false);
    }
    if plan.files.is_empty()
        || plan.files.iter().any(|file| {
            *file == "-"
                || file.starts_with('~')
                || file.contains(['*', '?', '['])
                || !cwd.join(file).is_file()
        })
    {
        return Err("pass an explicit regular patch file to git apply so docket can check staged paths; this guard cannot inspect stdin or expanded patch filenames".into());
    }
    // Git resolves patch direction, strip counts, directory prefixes and rename destinations.
    // Only pass parsing and selection options here, never options that can write files.
    let mut inspect = vec!["apply", "--numstat", "-z"];
    inspect.extend(plan.read_options.iter().map(String::as_str));
    inspect.push("--");
    inspect.extend(plan.files);
    let out = git(cwd, &inspect)?;
    if !out.status.success() {
        return Err(format!(
            "cannot check git apply patch paths: Git returned {}",
            out.status
        ));
    }
    for record in out
        .stdout
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let path = record
            .splitn(3, |byte| *byte == b'\t')
            .nth(2)
            .filter(|path| !path.is_empty())
            .ok_or("cannot read a destination from git apply --numstat")?;
        if python_suffix(path) {
            let path = std::str::from_utf8(path)
                .map_err(|err| format!("patch path is not valid UTF-8: {err}"))?;
            deny_new_python_at(root, Path::new(path))?;
        }
    }
    Ok(true)
}

fn parse<'a>(args: &[&'a str]) -> Result<Patch<'a>, String> {
    let mut patch = Patch::default();
    let mut args = args.iter().copied();
    while let Some(arg) = args.next() {
        if arg == "--" {
            patch.files.extend(args);
            break;
        }
        if arg == "-" || !arg.starts_with('-') {
            patch.files.push(arg);
        } else if arg.starts_with("--") {
            long_option(arg, &mut args, &mut patch)?;
        } else {
            short_options(arg, &mut args, &mut patch)?;
        }
    }
    Ok(patch)
}

fn long_option<'a>(
    arg: &str,
    args: &mut impl Iterator<Item = &'a str>,
    patch: &mut Patch<'a>,
) -> Result<(), String> {
    let (name, value) = arg
        .split_once('=')
        .map_or((arg, None), |(name, value)| (name, Some(value)));
    match name {
        "--directory" | "--exclude" | "--include" | "--whitespace" => {
            let value = value
                .or_else(|| args.next())
                .ok_or_else(|| format!("missing Git option value: {name}"))?;
            if name != "--whitespace" {
                patch.read_options.push(format!("{name}={value}"));
            }
        }
        _ if value.is_some() => return Err(unknown_option(arg)),
        "--index" | "--cached" | "--3way" | "--intent-to-add" => patch.indexed = true,
        "--stat" | "--numstat" | "--summary" | "--check" => patch.read_only = true,
        "--no-stat" | "--no-numstat" | "--no-summary" | "--no-check" => patch.read_only = false,
        "--apply" => patch.also_apply = true,
        "--no-apply" => patch.also_apply = false,
        "--reverse"
        | "--no-reverse"
        | "--no-directory"
        | "--no-add"
        | "--add"
        | "--recount"
        | "--no-recount"
        | "--unidiff-zero"
        | "--no-unidiff-zero"
        | "--inaccurate-eof"
        | "--no-inaccurate-eof"
        | "--allow-empty"
        | "--no-allow-empty" => patch.read_options.push(name.to_owned()),
        "--no-index"
        | "--no-cached"
        | "--no-3way"
        | "--no-intent-to-add"
        | "--unsafe-paths"
        | "--no-unsafe-paths"
        | "--ours"
        | "--theirs"
        | "--union"
        | "--ignore-space-change"
        | "--no-ignore-space-change"
        | "--ignore-whitespace"
        | "--no-ignore-whitespace"
        | "--reject"
        | "--no-reject"
        | "--allow-overlap"
        | "--no-allow-overlap"
        | "--quiet"
        | "--no-quiet"
        | "--verbose"
        | "--no-verbose" => {}
        _ => return Err(unknown_option(arg)),
    }
    Ok(())
}

fn short_options<'a>(
    arg: &str,
    args: &mut impl Iterator<Item = &'a str>,
    patch: &mut Patch<'a>,
) -> Result<(), String> {
    let mut letters = arg.chars();
    letters.next(); // The opening '-'.
    while let Some(letter) = letters.next() {
        match letter {
            '3' | 'N' => patch.indexed = true,
            'R' => patch.read_options.push("--reverse".into()),
            'v' | 'q' | 'z' => {}
            'p' | 'C' => {
                let value = if letters.as_str().is_empty() {
                    args.next()
                        .ok_or_else(|| format!("missing Git option value: -{letter}"))?
                } else {
                    letters.as_str()
                };
                if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(unknown_option(arg));
                }
                if letter == 'p' {
                    patch.read_options.push(format!("-p{value}"));
                }
                break;
            }
            _ => return Err(unknown_option(arg)),
        }
    }
    Ok(())
}

fn unknown_option(arg: &str) -> String {
    format!(
        "docket cannot check git apply option {arg}; use unabbreviated options and an explicit patch file"
    )
}
