#![cfg(unix)]
#[cfg(test)]
mod tests {
    use docket_core::Repository;
    use std::{fs, io::Write, os::unix::fs::PermissionsExt, process::Command};

    #[test]
    fn broken_link_never_uses_parent_origin_and_recovers() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(root)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        fs::create_dir(root.join("tickets")).unwrap();
        fs::File::create_new(root.join("docket.toml"))
            .unwrap()
            .write_all(b"prefix = 'photo'\ncode_repo = './darkroom'\nwork_branch = 'develop'\n")
            .unwrap();
        git(&["add", "docket.toml"]);
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "commit",
            "-qm",
            "link",
        ]);
        git(&[
            "remote",
            "add",
            "origin",
            "https://github.com/demo/private.git",
        ]);
        let code = root.join("darkroom");
        let check = |message: &str| {
            assert_eq!(Repository::load(root).unwrap().prefix(), Some("photo"));
            let error = Repository::branches(root)
                .expect_err("unavailable")
                .to_string();
            assert!(
                error.contains("darkroom") && error.contains(message),
                "{error}"
            );
            assert_eq!(Repository::code_remote(root), None);
        };
        check("not found");
        fs::create_dir(&code).unwrap();
        check("not found");
        git(&["init", "-q", "darkroom"]);
        git(&[
            "-C",
            "darkroom",
            "remote",
            "add",
            "origin",
            "https://github.com/demo/darkroom.git",
        ]);
        let original = Repository::code_link(root).unwrap();
        git(&[
            "-C",
            "darkroom",
            "remote",
            "set-url",
            "origin",
            "https://github.com/demo/changed.git",
        ]);
        assert_ne!(
            Repository::code_link(root).unwrap(),
            original,
            "refresh must detect a new remote at the same path"
        );
        fs::set_permissions(&code, fs::Permissions::from_mode(0o000)).unwrap();
        check("read code repo");
        fs::set_permissions(&code, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            Repository::code_remote(root)
                .unwrap()
                .repo()
                .unwrap()
                .slug(),
            "demo/changed"
        );
    }
}
