use std::{
    env,
    fs::File,
    io::{self, Read},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const LIMIT: u64 = 64 * 1024;
const SYSTEMD_MARKER: &str = "# managed by docket updater schedule\n";

fn regular_file(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_file())
}

/// Local updater root directory (`~/.local/share/docket/updater` unless overridden).
/// # Errors
/// Fails when no user home directory is available.
pub fn updater_dir() -> io::Result<PathBuf> {
    if let Some(path) = env::var_os("DOCKET_UPDATER_ROOT")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return Ok(path);
    }
    Ok(env::home_dir()
        .ok_or_else(|| io::Error::other("no user home directory"))?
        .join(".local/share/docket/updater"))
}

fn split_systemd_args(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if quoted && ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            quoted = !quoted;
        } else if !quoted && ch.is_whitespace() {
            if !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

fn read_bounded(path: &Path) -> Option<String> {
    if !regular_file(path) {
        return None;
    }
    let Ok(file) = File::open(path) else {
        return None;
    };
    let mut text = String::new();
    let Ok(_) = file.take(LIMIT).read_to_string(&mut text) else {
        return None;
    };
    Some(text)
}

fn parse_managed_script_from_schedule() -> Option<(PathBuf, PathBuf)> {
    let home = env::home_dir()?;
    if cfg!(target_os = "macos") {
        let plist = home.join("Library/LaunchAgents/org.docketapp.docket-updater.plist");
        let text = read_bounded(&plist)?;
        if !text.contains("<string>org.docketapp.docket-updater</string>") {
            return None;
        }
        let mut strings = Vec::new();
        let mut rest = text.as_str();
        while let Some(start) = rest.find("<string>") {
            let after = rest.get(start.saturating_add("<string>".len())..)?;
            let end = after.find("</string>")?;
            strings.push(after.get(..end)?.to_owned());
            rest = after.get(end.saturating_add("</string>".len())..)?;
        }
        let pos = strings
            .iter()
            .position(|s| Path::new(s).file_name() == Some("updater_schedule.py".as_ref()))?;
        let script = PathBuf::from(strings.get(pos)?);
        let python = pos
            .checked_sub(1)
            .and_then(|i| strings.get(i))
            .map_or_else(|| PathBuf::from("python3"), PathBuf::from);
        return (script.is_absolute() && regular_file(&script)).then_some((python, script));
    }
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".config"));
    let unit = config.join("systemd/user/docket-updater.service");
    let text = read_bounded(&unit)?;
    if !text.starts_with(SYSTEMD_MARKER) {
        return None;
    }
    let exec = text.lines().find_map(|l| l.strip_prefix("ExecStart="))?;
    let args = split_systemd_args(exec);
    let script = PathBuf::from(args.get(1)?);
    if script.is_absolute()
        && script.file_name() == Some("updater_schedule.py".as_ref())
        && regular_file(&script)
    {
        let python = args
            .first()
            .map_or_else(|| PathBuf::from("python3"), PathBuf::from);
        return Some((python, script));
    }
    None
}

fn find_updater_runner() -> Option<(PathBuf, PathBuf)> {
    if let Some(path) = env::var_os("DOCKET_UPDATER_SCRIPT")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && regular_file(p))
    {
        return Some((PathBuf::from("python3"), path));
    }
    if let Ok(exe) = env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..5 {
            let Some(current) = dir else {
                break;
            };
            let candidate = current.join("scripts/updater_schedule.py");
            if regular_file(&candidate) {
                return Some((PathBuf::from("python3"), candidate));
            }
            dir = current.parent();
        }
    }
    parse_managed_script_from_schedule()
}

/// Hand off a verified relaunch click to the local updater in its own process group.
/// # Errors
/// Fails when the managed updater script cannot be located, fails to spawn, or exits non-zero.
pub fn run_updater_relaunch(pid: u32) -> io::Result<()> {
    let (python, script) = find_updater_runner()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "updater_schedule.py not found"))?;
    let mut cmd = Command::new(&python);
    cmd.arg(&script)
        .arg("--relaunch")
        .arg("--wait-pid")
        .arg(pid.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let status = cmd.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "updater relaunch exited with {status}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_systemd_args_handles_quoted_paths_with_spaces() {
        let args = split_systemd_args(
            r#""/home/me/my python/python3" "/home/me/my docket/scripts/updater_schedule.py" --trigger timer"#,
        );
        assert_eq!(
            args,
            vec![
                "/home/me/my python/python3",
                "/home/me/my docket/scripts/updater_schedule.py",
                "--trigger",
                "timer",
            ]
        );
    }
}
