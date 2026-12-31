//! Publish one signed app and CLI, restoring the previous pair if install fails.
use signal_hook::{SigId, consts::SIGINT, flag, low_level};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::SystemTime,
};

const IDENTIFIER: &str = "org.docketapp.Docket";

#[cfg(test)]
mod tests;

struct Interrupt {
    pending: Arc<AtomicBool>,
    handler: SigId,
}

impl Interrupt {
    fn register() -> io::Result<Self> {
        let pending = Arc::new(AtomicBool::new(false));
        let handler = flag::register(SIGINT, Arc::clone(&pending))?;
        Ok(Self { pending, handler })
    }

    fn check(&self) -> io::Result<()> {
        if self.pending.load(Ordering::Relaxed) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Docket install interrupted",
            ));
        }
        Ok(())
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        low_level::unregister(self.handler);
    }
}

pub(super) fn install(home: &Path, cargo_root: &Path, updater: &Path) -> io::Result<()> {
    let apps = home.join("Applications");
    let app = apps.join("Docket.app");
    destination(&app, updater)?;
    let commit = revision()?;
    fs::create_dir_all(&apps)?;
    let bin = cargo_root.join("bin");
    fs::create_dir_all(&bin)?;
    let lock = super::open_dir(&bin)?;
    lock.try_lock().map_err(io::Error::other)?;
    let cli = bin.join("docket");
    let rollback = tempfile::tempdir_in(&bin)?;
    let previous = rollback.path().join("previous");
    let had_cli = backup_cli(&cli, &previous, updater)?;
    // Turn Ctrl-C into a returned error so rollback runs even if Cargo already
    // replaced the live CLI. Keep the handler active until rollback is finished.
    let interrupt = Interrupt::register()?;
    let result = build_pair(&cli, cargo_root, &app, &commit, updater, &interrupt);
    if let Err(error) = result {
        let restored = if had_cli {
            fs::rename(&previous, &cli)
        } else {
            match fs::remove_file(&cli) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                result => result,
            }
        };
        if let Err(restore) = restored {
            let backup = rollback.keep();
            return Err(io::Error::other(format!(
                "{error}; could not restore CLI: {restore} (backup directory: {})",
                backup.display()
            )));
        }
        return Err(error);
    }
    writeln!(
        io::stdout().lock(),
        "{commit}\n{}\n{}",
        cli.display(),
        app.display()
    )
}

fn backup_cli(cli: &Path, previous: &Path, updater: &Path) -> io::Result<bool> {
    let meta = match cli.symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        result => result?,
    };
    if meta.is_symlink() {
        if !super::managed_update_link(cli, updater, "bin/docket") {
            return Err(io::Error::other(format!(
                "Refusing to replace linked {}",
                cli.display()
            )));
        }
        std::os::unix::fs::symlink(cli.read_link()?, previous)?;
    } else {
        fs::copy(cli, previous)?;
    }
    Ok(true)
}

fn build_pair(
    cli: &Path,
    cargo_root: &Path,
    app: &Path,
    commit: &str,
    updater: &Path,
    interrupt: &Interrupt,
) -> io::Result<()> {
    interrupt.check()?;
    let mut cargo = super::cargo();
    cargo.arg("--root").arg(cargo_root).arg("--force");
    let status = cargo.status()?;
    interrupt.check()?;
    super::check(&cargo, status)?;
    if revision()? != commit {
        return Err(io::Error::other("Checkout changed during install"));
    }
    let version = text(Command::new(cli).arg("--version"))?;
    let number = version
        .strip_prefix("docket ")
        .filter(|value| {
            !value.is_empty()
                && value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".-+".contains(&c))
        })
        .ok_or_else(|| io::Error::other("invalid Docket version"))?;
    let apps = app
        .parent()
        .ok_or_else(|| io::Error::other("missing Applications directory"))?;
    let temp = tempfile::tempdir_in(apps)?;
    let stage = temp.path().join("Docket.app");
    let contents = stage.join("Contents");
    fs::create_dir_all(contents.join("MacOS"))?;
    let binary = contents.join("MacOS/Docket");
    fs::copy(cli, &binary)?;
    fs::create_dir(contents.join("Resources"))?;
    fs::copy(
        "scripts/mac/Docket.icns",
        contents.join("Resources/Docket.icns"),
    )?;
    File::create(contents.join("Info.plist"))?.write_all(plist(commit, number).as_bytes())?;
    sign(
        Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-"])
            .arg(&stage),
    )?;
    if text(Command::new(&binary).arg("--version"))? != version {
        return Err(io::Error::other("Docket versions differ"));
    }
    destination(app, updater)?;
    interrupt.check()?;
    let previous = temp.path().join("previous");
    let had_app = match fs::rename(app, &previous) {
        Ok(()) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };
    if let Err(error) = publish(&stage, app, interrupt) {
        if had_app && let Err(restore) = fs::rename(&previous, app) {
            let backup = temp.keep();
            return Err(io::Error::other(format!(
                "{error}; could not restore app: {restore} (backup directory: {})",
                backup.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

fn publish(stage: &Path, app: &Path, interrupt: &Interrupt) -> io::Result<()> {
    fs::rename(stage, app)?;
    let verify = File::open(app)
        .and_then(|dir| dir.set_modified(SystemTime::now()))
        .and_then(|()| {
            sign(
                Command::new("/usr/bin/codesign")
                    .args(["--verify", "--strict"])
                    .arg(app),
            )
        })
        .and_then(|()| interrupt.check());
    if let Err(error) = verify {
        fs::rename(app, stage)?;
        return Err(error);
    }
    Ok(())
}

fn sign(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    super::check(command, status)
}

fn destination(app: &Path, updater: &Path) -> io::Result<()> {
    match app.symlink_metadata() {
        Ok(meta) if meta.is_symlink() => {
            if super::managed_update_link(app, updater, "Docket.app") {
                return Ok(());
            }
        }
        Ok(meta) if meta.is_dir() => {
            let contents = app.join("Contents");
            let plist = contents.join("Info.plist");
            if contents.symlink_metadata().is_ok_and(|meta| meta.is_dir())
                && plist.symlink_metadata().is_ok_and(|meta| meta.is_file())
                && plist_equals(&plist, "DocketManaged", "bool", "true")
                && plist_equals(&plist, "CFBundleIdentifier", "string", IDENTIFIER)
            {
                return Ok(());
            }
        }
        Ok(_) => (),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    Err(io::Error::other(format!(
        "Refusing to replace unmanaged {}",
        app.display()
    )))
}

pub(super) fn plist_equals(path: &Path, key: &str, kind: &str, value: &str) -> bool {
    Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-expect", kind, "-n"])
        .arg(path)
        .output()
        .is_ok_and(|result| result.status.success() && result.stdout == value.as_bytes())
}

fn revision() -> io::Result<String> {
    if !text(Command::new("git").args([
        "status",
        "--porcelain",
        "--",
        "Cargo.toml",
        "Cargo.lock",
        "crates",
        "scripts/mac",
    ]))?
    .is_empty()
    {
        return Err(io::Error::other("Commit source changes before installing"));
    }
    let commit = text(Command::new("git").args(["rev-parse", "HEAD"]))?;
    if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(io::Error::other("invalid Git revision"));
    }
    Ok(commit)
}

fn text(command: &mut Command) -> io::Result<String> {
    let output = command.output()?;
    super::check(command, output.status)?;
    String::from_utf8(output.stdout)
        .map(|text| text.trim().into())
        .map_err(io::Error::other)
}

fn plist(commit: &str, number: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
    <key>CFBundleIdentifier</key><string>{IDENTIFIER}</string>
    <key>CFBundleName</key><string>Docket</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleExecutable</key><string>Docket</string>
    <key>CFBundleIconFile</key><string>Docket.icns</string>
    <key>CFBundleShortVersionString</key><string>{number}</string>
    <key>CFBundleVersion</key><string>{number}</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>DocketManaged</key><true/>
    <key>DocketCommit</key><string>{commit}</string>
</dict></plist>
"#
    )
}
