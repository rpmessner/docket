use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

// Use a subprocess so SIGINT goes to the installer and cannot interrupt the test harness.
#[test]
fn ctrl_c_after_cargo_replaces_the_cli_restores_the_previous_install() {
    const HOME_FIXTURE: &str = "DOCKET_MAC_INTERRUPT_TEST_HOME";
    if let Some(home) = env::var_os(HOME_FIXTURE) {
        let home = PathBuf::from(home);
        let error = super::install(&home, &home.join(".cargo"), &home.join("updater")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted, "{error}");
        return;
    }

    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path();
    let tools = home.join("tools");
    let bin = home.join(".cargo/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir(&tools).unwrap();
    tool(
        &tools.join("git"),
        "if [ \"$1\" = rev-parse ]; then echo 1111111111111111111111111111111111111111; fi",
    );
    tool(
        &tools.join("cargo"),
        "printf 'new CLI' > \"$HOME/.cargo/bin/docket\"\nkill -INT \"$PPID\"",
    );
    let cli = bin.join("docket");
    File::create(&cli)
        .unwrap()
        .write_all(b"previous CLI")
        .unwrap();

    let interrupt = || {
        Command::new(env::current_exe().unwrap())
            .args(["--exact", "install::host::mac::tests::ctrl_c_after_cargo_replaces_the_cli_restores_the_previous_install"])
            .current_dir(home)
            .env_clear()
            .env(HOME_FIXTURE, home)
            .env("HOME", home)
            .env("PATH", format!("{}:/usr/bin:/bin", tools.display()))
            .output()
            .unwrap()
    };
    let out = interrupt();
    assert_eq!(fs::read_to_string(&cli).unwrap(), "previous CLI", "{out:?}");
    assert!(!home.join("Applications/Docket.app").exists());
    assert!(out.status.success(), "{out:?}");

    fs::remove_file(&cli).unwrap();
    let out = interrupt();
    assert!(!cli.exists(), "canceled first install left a CLI: {out:?}");
    assert!(!home.join("Applications/Docket.app").exists());
    assert!(out.status.success(), "{out:?}");
}

fn tool(path: &Path, script: &str) {
    let mut file = File::create(path).unwrap();
    writeln!(file, "#!/bin/sh\nset -eu\n{script}").unwrap();
    file.set_permissions(fs::Permissions::from_mode(0o755))
        .unwrap();
}
