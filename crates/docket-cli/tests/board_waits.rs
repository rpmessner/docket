mod fixtures;
mod support;

#[cfg(test)]
mod tests {
    use super::{fixtures, support};
    use docket_core::{
        Repository,
        column::{Actor, Change, Column, Event, Move, Run},
    };
    use serde::Deserialize;
    use std::{
        path::Path,
        process::{Command, Output},
    };

    #[derive(Deserialize)]
    struct Filed {
        id: String,
    }

    fn cli(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(support::sandbox(root))
            .env("HC_TERMINAL_ID", "t42")
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    }

    fn run(root: &Path, args: &[&str]) -> Vec<u8> {
        let out = cli(root, args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    }

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(dir.path())
                .status()
                .unwrap()
                .success()
        );
        run(dir.path(), &["init", "--prefix", "app"]);
        dir
    }

    fn file(root: &Path) -> String {
        serde_json::from_slice::<Filed>(&run(
            root,
            &["new", "Work", "--body", fixtures::proposal()],
        ))
        .unwrap()
        .id
    }

    fn schedule(root: &Path, id: &str) {
        Repository::move_column(
            root,
            id,
            None,
            Change {
                actor: Actor::Owner,
                cause: Event::Schedule,
                run: Run::Idle,
                public_reason: None,
                at: jiff::Timestamp::now(),
            },
        )
        .unwrap();
    }

    fn saved(root: &Path, id: &str) -> Move {
        Repository::load(root)
            .unwrap()
            .get(id)
            .unwrap()
            .column_move()
            .unwrap()
            .clone()
    }

    #[test]
    fn only_the_cards_open_step_can_be_linked_and_clear_waits_for_its_outcome() {
        let dir = fixture();
        let root = dir.path();
        let card = file(root);
        let other = file(root);
        schedule(root, &card);
        let ask = |id| {
            serde_json::from_slice::<Filed>(&run(
                root,
                &[
                    "step",
                    "create",
                    "Connect display",
                    "--then",
                    "Check layout",
                    "--ticket",
                    id,
                ],
            ))
            .unwrap()
            .id
        };
        let own = ask(&card);
        let wrong = ask(&other);
        let wait = |id| {
            cli(
                root,
                &[
                    "column",
                    "wait",
                    &card,
                    "--reason",
                    "Waiting for hardware",
                    "--waits-on",
                    id,
                ],
            )
        };
        let ready = saved(root, &card);
        assert!(!wait(&wrong).status.success());
        assert_eq!(saved(root, &card), ready);
        let linked = wait(&own);
        assert!(linked.status.success(), "{linked:?}");
        let blocked = saved(root, &card);
        assert_eq!(blocked.column(), Column::Blocked);
        assert_eq!(blocked.wait_target(), Some(own.as_str()));
        assert_eq!(blocked.public_reason(), Some("Waiting for hardware"));
        assert!(!cli(root, &["column", "clear", &card]).status.success());
        assert_eq!(saved(root, &card), blocked);
        run(root, &["step", "withdraw", &own]);
        run(root, &["column", "clear", &card]);
        assert_eq!(saved(root, &card).column(), Column::Ready);
        assert!(!root.join(".git/docket/hold").exists());
    }
}
