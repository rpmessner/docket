#[cfg(test)]
#[cfg(unix)]
mod routing {
    use serde::Deserialize;
    use std::io::Write;
    use std::{
        collections::BTreeMap,
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        path::PathBuf,
        process::Command,
    };

    #[derive(Deserialize, Debug)]
    struct Route {
        source: String,
        address: Option<String>,
        #[serde(default)]
        addresses: Vec<String>,
        fix: Option<String>,
    }

    #[test]
    fn live_agents_precede_config_and_ambiguity_stops_fallback() {
        let dir = tempfile::tempdir().expect("fixture");
        let root = dir.path();
        fs::create_dir(root.join("docket")).expect("config");
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .expect("init")
                .success()
        );
        assert!(
            Command::new("git")
                .args(["worktree", "add", "-q", "--orphan", "-b", "topic", "linked"])
                .current_dir(root)
                .status()
                .expect("linked checkout")
                .success()
        );
        symlink(root, root.join("alias")).expect("alias");
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).expect("config"),
            "repos = ['{0}']\ncoordinator = 't2'\n[coordinators]\n'{0}' = 't1'",
            root.display()
        )
        .expect("config");
        let hc = root.join("hc");
        fs::File::create_new(&hc).expect("stub").write_all(br#"#!/bin/sh
if test "$1" = ls; then
 echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t2","state":"live"},{"address":"t3","state":"live"},{"address":"t4","state":"live"},{"address":"t5","state":"live"},{"address":"t6","state":"live"}]}'
 exit 0
fi
test "$1" = get || exit 1
cwd=$PWD/alias
labels='{}'
parent=null
program=pi
status=idle
case "$2" in
 t1) cwd=$PWD/docket; test "$MODE" != global || program=sh ;;
 t2) cwd=$PWD/linked ;;
 t3) labels='{"ticket":"test-1"}' ;;
 t4) parent='"t1"' ;;
 t5) case "$MODE" in blocked) status=blocked ;; moved) cwd=$PWD/docket; labels='{"role":"coordinator"}' ;; label) labels='{"role":"coordinator"}' ;; repo|global) program=sh ;; esac ;;
 t6) case "$MODE" in label|two) ;; *) echo '{"state":"live","labels":{},"foreground":{"name":"sh","cwd":"'"$cwd"'"}}'; exit 0 ;; esac ;;
esac
echo '{"address":"'"$2"'","state":"live","parent":'"$parent"',"cwd":"'"$PWD"'","labels":'"$labels"',"status":{"app":"pi","state":"'"$status"'"},"foreground":{"name":"'"$program"'","cwd":"'"$cwd"'"}}'
"#).expect("stub");
        fs::set_permissions(&hc, fs::Permissions::from_mode(0o700)).expect("chmod");
        let resolve = |mode: &str| {
            let output = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .env("XDG_CONFIG_HOME", root)
                .env(
                    "PATH",
                    if mode == "offline" {
                        root.as_os_str().to_owned()
                    } else {
                        std::env::join_paths([root, std::path::Path::new("/usr/bin")])
                            .expect("path")
                    },
                )
                .env("MODE", mode)
                .args(["coordinator", "--json"])
                .output()
                .expect("run");
            assert!(output.status.success(), "{output:?}");
            let mut routes: BTreeMap<PathBuf, Route> =
                serde_json::from_slice(&output.stdout).expect("routes");
            routes.remove(root).expect("configured repo")
        };
        for (source, id) in [
            ("agent", "t5"),
            ("label", "t5"),
            ("repo", "t1"),
            ("global", "t2"),
        ] {
            let route = resolve(source);
            assert_eq!(route.source, source);
            assert_eq!(route.address.as_deref(), Some(id));
        }
        assert_eq!(resolve("blocked").source, "unreachable");
        assert_eq!(resolve("moved").source, "label");
        let both = resolve("two");
        assert_eq!(both.source, "ambiguous");
        assert_eq!(both.address, None);
        assert_eq!(both.addresses, ["t5", "t6"]);
        assert_eq!(
            both.fix.as_deref(),
            Some("label one of them role=coordinator")
        );
        fs::remove_file(hc).expect("remove stub");
        symlink("/usr/bin/git", root.join("git")).expect("keep git while hc is offline");
        assert_eq!(resolve("offline").source, "unreachable");
    }
}
