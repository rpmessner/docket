//! Manual install, bootstrapped from the source checkout with `cargo run`.
mod mac;
mod retire;

use nix::{fcntl::OFlag, sys::stat::Mode, unistd::getuid};
use serde::{Deserialize, de::IgnoredAny};
use std::{
    collections::BTreeMap,
    env,
    fs::File,
    io::{self, Write},
    os::unix::fs::MetadataExt,
    path::Path,
    process::{Command, ExitCode, ExitStatus},
};

pub(super) fn run(
    cli_only: bool,
    preflight: impl FnOnce(&Path) -> io::Result<()>,
    record_install: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<ExitCode> {
    let macos = cfg!(target_os = "macos");
    if macos && cli_only {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--no-default-features is only supported on Linux",
        ));
    }
    let home = env::home_dir()
        .filter(|home| home.is_absolute())
        .ok_or_else(|| io::Error::other("no absolute home directory"))?;
    preflight(&home)?;
    let updater = home.join(".local/share/docket/updater");
    if let Err(error) = retire::updates(&home, &updater, macos) {
        writeln!(
            io::stderr().lock(),
            "Warning: could not fully remove automatic Docket updates: {error}"
        )?;
    }
    let cargo_root = home.join(".cargo");
    if macos {
        let commit = mac::install(&home, &cargo_root, &updater)?;
        record_install(&commit)?;
        return Ok(ExitCode::SUCCESS);
    }
    let cli = cargo_root.join("bin/docket");
    let commit = revision()?;
    let mut build = cargo(&commit);
    if cli.is_symlink() {
        if !managed_update_link(&cli, &updater, "bin/docket") {
            return Err(io::Error::other(format!(
                "Refusing to replace linked {}",
                cli.display()
            )));
        }
        build.arg("--root").arg(cargo_root).arg("--force");
    }
    if cli_only {
        build.arg("--no-default-features");
    }
    let status = build.status()?;
    if status.success() && !cli_only {
        if revision()? != commit {
            return Err(io::Error::other("Checkout changed during install"));
        }
        record_install(&commit)?;
    }
    Ok(ExitCode::from(
        u8::try_from(status.code().unwrap_or(1)).unwrap_or(1),
    ))
}

fn cargo(commit: &str) -> Command {
    let mut command = Command::new("cargo");
    command
        .args(["install", "--path", "crates/docket-cli", "--locked"])
        .env("DOCKET_SOURCE_SHA", commit);
    command
}

fn revision() -> io::Result<String> {
    let commit = text(Command::new("git").args(["rev-parse", "HEAD"]))?;
    if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(io::Error::other("invalid Git revision"));
    }
    Ok(commit)
}

fn text(command: &mut Command) -> io::Result<String> {
    let output = command.output()?;
    check(command, output.status)?;
    String::from_utf8(output.stdout)
        .map(|text| text.trim().into())
        .map_err(io::Error::other)
}

fn check(command: &Command, status: ExitStatus) -> io::Result<()> {
    if status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!("{command:?} failed: {status}")))
}

fn open_dir(path: &Path) -> io::Result<File> {
    Ok(nix::fcntl::open(
        path,
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )?
    .into())
}

fn private_dir(path: &Path) -> io::Result<File> {
    if path.canonicalize()? != path {
        return Err(io::Error::other("redirected generation root"));
    }
    let dir = open_dir(path)?;
    let meta = dir.metadata()?;
    if meta.uid() != getuid().as_raw() || meta.mode() & 0o077 != 0 {
        return Err(io::Error::other(
            "generation root must be private and owned by this user",
        ));
    }
    Ok(dir)
}

#[derive(Deserialize)]
struct Manifest {
    version: u64,
    builds: BTreeMap<String, Option<IgnoredAny>>,
    bindings: Option<Bindings>,
}

#[derive(Deserialize)]
struct Bindings {
    links: BTreeMap<String, String>,
}

fn managed_update_link(path: &Path, updater: &Path, component: &str) -> bool {
    let target = updater.join("current").join(component);
    if !path
        .parent()
        .is_some_and(|parent| parent.canonicalize().is_ok_and(|actual| actual == parent))
        || !path.read_link().is_ok_and(|link| link == target)
        || private_dir(updater).is_err()
    {
        return false;
    }
    let manifest = updater.join("install.json");
    if !manifest.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
        return false;
    }
    let Ok(file) = File::open(manifest) else {
        return false;
    };
    let Ok(Manifest {
        version: 1,
        builds,
        bindings: Some(bindings),
    }) = serde_json::from_reader(file)
    else {
        return false;
    };
    builds.keys().all(|name| {
        name.strip_prefix("build-").is_some_and(|name| {
            name.len() == 32
                && name
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        })
    }) && path
        .to_str()
        .and_then(|path| bindings.links.get(path))
        .is_some_and(|bound| target.as_os_str() == bound.as_str())
}
