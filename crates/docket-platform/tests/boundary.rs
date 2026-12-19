//! Lexical tripwire for production sources, not a Rust parser.
#[cfg(test)]
mod tests {
    use std::{fs, io, path::Path};

    const PLATFORM_NAMES: &[&str] = &[
        "rustix",
        "std::os",
        "os::unix",
        "os::windows",
        "os::fd",
        "os::linux",
        "os::macos",
        "os::raw",
        "os::{",
        "::os,",
        "::os}",
        ".set_nonblocking(",
        ".set_read_timeout(",
        ".set_write_timeout(",
        "OpenOptionsExt",
        "PermissionsExt",
        "MetadataExt",
        "FileTypeExt",
        "libc::",
        "nix::",
        "UnixStream",
        "UnixListener",
        "inotify",
        "openat2",
        "\"XDG_",
        "home_dir(",
        "omarchy/",
        "gpui_platform",
        ".open_with_system(",
        ".open_url(",
        ".capture_screenshot(",
        ".read_from_clipboard(",
        ".write_to_clipboard(",
        "target_os",
        "cfg(unix)",
        "cfg(windows)",
        "\"xdg-open\"",
        "\"notify-send\"",
        "notify_rust",
        "\"FOREMAN_CONFIG_DIR\"",
        "\"DOCKET_CONFIG_DIR\"",
        "\".config/",
        "\".local/state",
        "\".sock\"",
        "\"hyprctl\"",
        "\"WAYLAND_DISPLAY\"",
        "\"DISPLAY\"",
        "::new(\"date\")",
        "\"/proc/",
        "\"/dev/",
    ];

    fn scan(dir: &Path, violations: &mut Vec<String>) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                scan(&path, violations)?;
            } else if path.extension().is_some_and(|ext| ext == "rs")
                && !matches!(
                    path.file_name().and_then(|s| s.to_str()),
                    Some("tests.rs" | "input_tests.rs")
                )
            {
                let source = fs::read_to_string(&path)?;
                let mut fixture = false;
                let mut previous = "";
                let mut code = String::new();
                for line in source.lines() {
                    if previous == "#[cfg(test)]" && line == "mod tests {" {
                        fixture = true;
                    }
                    previous = line;
                    if fixture {
                        fixture = line != "}";
                    } else if !line.trim_start().starts_with("//") {
                        code.extend(line.chars().filter(|c| !c.is_whitespace()));
                    }
                }
                for name in PLATFORM_NAMES {
                    if code.contains(name) {
                        violations.push(format!("{}: {name}", path.display()));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn platform_names_stay_in_platform() -> io::Result<()> {
        let mut violations = Vec::new();
        for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))? {
            let path = entry?.path();
            if !path.ends_with("docket-platform") && path.join("src").is_dir() {
                scan(&path.join("src"), &mut violations)?;
            }
        }
        if !violations.is_empty() {
            return Err(io::Error::other(format!(
                "move OS calls to docket-platform:\n{}",
                violations.join("\n")
            )));
        }
        Ok(())
    }
}
