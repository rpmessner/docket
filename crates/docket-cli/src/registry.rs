use crate::{CliError, output, usage};
use serde::Serialize;
use std::{
    env, fs,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Serialize)]
struct RegistryFile {
    source: &'static str,
    destination: &'static str,
}

const FILES: [RegistryFile; 2] = [
    RegistryFile {
        source: "foreman.toml",
        destination: "projects.toml",
    },
    RegistryFile {
        source: "foreman.local.toml",
        destination: "projects.local.toml",
    },
];

#[derive(Default, Serialize)]
struct Report {
    copied: Vec<RegistryFile>,
    skipped: Vec<RegistryFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

fn foreman_dir() -> Option<PathBuf> {
    env::var_os("FOREMAN_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".config/foreman")))
}

fn at(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

fn copy_new(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<bool> {
    let path = dir.join(name);
    fs::create_dir_all(dir).map_err(|e| at(dir, &e))?;
    match path.symlink_metadata() {
        Ok(_) => return Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(at(&path, &e)),
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| at(&path, &e))?;
    temp.write_all(bytes)
        .and_then(|()| temp.as_file().sync_all())
        .map_err(|e| at(&path, &e))?;
    match temp.persist_noclobber(&path) {
        Ok(_) => Ok(true),
        Err(e) if e.error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(at(&path, &e.error)),
    }
}

pub(super) fn adopt(json: bool) -> Result<(), CliError> {
    let mut report = Report::default();
    if let Some(source) = foreman_dir() {
        for file in FILES {
            let path = source.join(file.source);
            let bytes = match fs::read(&path) {
                Ok(bytes) => bytes,
                Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                    continue;
                }
                Err(e) => return Err(at(&path, &e).into()),
            };
            let dir = docket_platform::registry_dir().ok_or_else(|| {
                usage("Cannot find Docket's registry folder. Set DOCKET_CONFIG_DIR.")
            })?;
            if copy_new(&dir, file.destination, &bytes)? {
                report.copied.push(file);
            } else {
                report.skipped.push(file);
            }
        }
    }
    if report.copied.is_empty() && report.skipped.is_empty() {
        report.message =
            Some("No Foreman registry files found (foreman.toml or foreman.local.toml).");
    }
    if json {
        return output::json(&report).map_err(CliError::Stdout);
    }
    let mut out = io::stdout().lock();
    if let Some(message) = report.message {
        writeln!(out, "{message}").map_err(CliError::Stdout)?;
    }
    for file in report.copied {
        writeln!(out, "Copied {} to {}.", file.source, file.destination)
            .map_err(CliError::Stdout)?;
    }
    for file in report.skipped {
        writeln!(
            out,
            "Skipped {}: {} already exists.",
            file.source, file.destination
        )
        .map_err(CliError::Stdout)?;
    }
    Ok(())
}
