#[cfg(unix)]
mod executable;
#[cfg(unix)]
mod support;
#[cfg(test)]
#[cfg(unix)]
mod routing {
    use serde::Deserialize;
    use std::io::Write;
    use std::{collections::BTreeMap, fs, os::unix::fs::symlink, path::PathBuf, process::Command};

    #[derive(Deserialize, Debug)]
    struct Route {
        source: String,
        address: Option<String>,
        global_address: Option<String>,
        warning: Option<String>,
        #[serde(default)]
        addresses: Vec<String>,
        fix: Option<String>,
    }

    #[test]
    fn blocked_coordinator_reports_global_coverage_and_label_warning() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(root.join("tickets")).unwrap();
        fs::create_dir(root.join("docket")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = ['{}']",
            root.display()
        )
        .unwrap();
        let hc = root.join("hc");
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
if test -f stopped; then : > started; fi
case "$1:$2" in
 ls:*) echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t5","state":"live"}]}' ;;
 get:t1) echo '{"address":"t1","state":"live","cwd":"/","labels":{"role":"global-coordinator"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi","cwd":"/"}}' ;;
 get:t5) echo '{"address":"t5","state":"live","cwd":"'"$PWD"'","labels":{"role":"coordinator"},"status":{"app":"pi","state":"blocked"},"foreground":{"name":"pi","cwd":"'"$PWD"'"}}' ;;
 *) exit 1 ;;
esac
"#,
            0o700,
        );
        let run = |args: &[&str], socket: &str| {
            let output = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&root)
                .envs(super::support::sandbox(&root))
                .env("HC_SOCKET", root.join(socket))
                .env(
                    "PATH",
                    std::env::join_paths([root.as_path(), std::path::Path::new("/usr/bin")])
                        .unwrap(),
                )
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap()
        };
        let routes: BTreeMap<PathBuf, Route> =
            serde_json::from_str(&run(&["coordinator", "--json"], "hc.sock")).unwrap();
        let warning = "t5 cannot receive notices. Remove its role=coordinator label.";
        let repo = routes.get(&root).unwrap();
        assert_eq!(repo.source, "covered");
        assert_eq!(repo.global_address.as_deref(), Some("t1"));
        assert_eq!(repo.address, None);
        assert_eq!(repo.warning.as_deref(), Some(warning));
        assert!(run(&["coordinator"], "hc.sock").contains(warning));
        assert!(run(&["check", "--json"], "hc.sock").contains(warning));

        fs::File::create(root.join("stopped")).unwrap();
        // A socket file can remain after its listener exits.
        let stale = std::os::unix::net::UnixListener::bind(root.join("stale.sock")).unwrap();
        drop(stale);
        let routes: BTreeMap<PathBuf, Route> =
            serde_json::from_str(&run(&["coordinator", "--json"], "stale.sock")).unwrap();
        assert!(!root.join("started").exists(), "a read would start Herdr");
        assert_eq!(routes[&root].source, "unreachable");
    }

    #[test]
    fn check_names_both_replacements() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        fs::create_dir(root.join("tickets")).unwrap();
        fs::create_dir(root.join("docket")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "coordinator='t1'\n[coordinators]\n'/site'='t2'"
        )
        .unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(["check", "--json"])
            .output()
            .unwrap();
        let report = String::from_utf8(result.stdout).unwrap();
        assert!(
            report.contains("coordinator is deprecated. Use role=global-coordinator."),
            "{report}"
        );
        assert!(
            report.contains("[coordinators] is deprecated. Use role=coordinator."),
            "{report}"
        );
    }

    #[test]
    fn labels_precede_config_and_coverage_never_exposes_a_focus_target() {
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
        crate::executable::install(
            &hc,
            r#"#!/bin/sh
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
 t1) cwd=$PWD/docket; case "$MODE" in global|covered) program=sh ;; esac ;;
 t6) case "$MODE" in covered) cwd=/; labels='{"role":"global-coordinator"}'; echo '{"address":"t6","state":"live","cwd":"/","labels":{"role":"global-coordinator"},"status":{"app":"pi","state":"idle"},"foreground":{"name":"pi","cwd":"/"}}'; exit 0 ;; two) labels='{"role":"coordinator"}' ;; esac ;;
 t2) cwd=$PWD/linked ;;
 t3) labels='{"ticket":"test-1"}' ;;
 t4) parent='"t1"' ;;
 t5) case "$MODE" in scoped) labels='{"role":"coordinator","scope":"test-a"}' ;; malformed) labels='{"role":"coordinator","scope":""}' ;; null) labels='{"role":"coordinator","scope":null}' ;; blocked) status=blocked ;; moved) cwd=$PWD/docket; labels='{"role":"coordinator"}' ;; label|two) labels='{"role":"coordinator"}' ;; repo|global) program=sh ;; esac ;;
esac
echo '{"address":"'"$2"'","state":"live","parent":'"$parent"',"cwd":"'"$PWD"'","labels":'"$labels"',"status":{"app":"pi","state":"'"$status"'"},"foreground":{"name":"'"$program"'","cwd":"'"$cwd"'"}}'
"#,
            0o700,
        );
        let resolve = |mode: &str| {
            let output = Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(root)
                .envs(super::support::sandbox(root))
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
            let global = routes
                .remove(&PathBuf::from("global"))
                .expect("global record");
            if mode == "covered" {
                assert_eq!(global.source, "global");
                assert_eq!(global.address.as_deref(), Some("t6"));
            }
            if mode == "global" {
                assert_eq!(global.source, "global_config");
            }
            routes.remove(root).expect("configured repo")
        };
        assert_roles(resolve);
        assert_eq!(resolve("scoped").address.as_deref(), Some("t1"));
        for mode in ["malformed", "null"] {
            assert_eq!(resolve(mode).source, "conflict");
        }
        fs::remove_file(hc).expect("remove stub");
        symlink("/usr/bin/git", root.join("git")).expect("keep git while hc is offline");
        assert_eq!(resolve("offline").source, "unreachable");
    }

    fn assert_roles(resolve: impl Fn(&str) -> Route) {
        for (mode, source, id) in [
            ("agent", "repo_config", "t1"),
            ("label", "own", "t5"),
            ("repo", "repo_config", "t1"),
        ] {
            let route = resolve(mode);
            assert_eq!(route.source, source);
            assert_eq!(route.address.as_deref(), Some(id));
        }
        for (mode, id) in [("global", "t2"), ("covered", "t6")] {
            let route = resolve(mode);
            assert_eq!(route.source, "covered");
            assert_eq!(route.address, None);
            assert_eq!(route.global_address.as_deref(), Some(id));
            assert_eq!(route.warning, None);
        }
        assert_eq!(resolve("blocked").source, "repo_config");
        assert_eq!(resolve("moved").source, "own");
        let both = resolve("two");
        assert_eq!(both.source, "ambiguous");
        assert_eq!(both.address, None);
        assert_eq!(both.addresses, ["t5", "t6"]);
        assert_eq!(
            both.fix.as_deref(),
            Some("keep only one role=coordinator label")
        );
    }
}
