#[cfg(unix)]
mod executable;
mod support;
#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        process::{Command, Output},
    };
    use tempfile::TempDir;

    const REVIEW: &str = r#"---
{
  "id": "test-q-0123456789abcdef",
  "ticket": "test-1",
  "title": "Results of research test-1",
  "kind": "review",
  "options": [],
  "recommendation": null,
  "asked_by": null,
  "status": "open",
  "created": "2026-12-18T10:00:00Z",
  "answered": null,
  "answer": null
}
---

Read the note.

## Evidence

## History
"#;

    struct Repo {
        _dir: TempDir,
        cwd: PathBuf,
    }

    impl Repo {
        fn new(review: bool) -> Self {
            let dir = tempfile::tempdir().expect("scratch");
            let cwd = dir.path().to_owned();
            let repo = Self { _dir: dir, cwd };
            repo.git(&["init", "-q"]);
            fs::create_dir(repo.cwd.join("tickets")).expect("tickets");
            fs::write(
                repo.cwd.join("tickets/test-1.md"),
                include_str!("../../docket-core/tests/fixtures/canonical.ticket"),
            )
            .expect("ticket");
            fs::write(repo.cwd.join("docket.toml"), "prefix = 'test'\n").expect("config");
            if review {
                fs::create_dir(repo.cwd.join("questions")).expect("questions");
                fs::write(
                    repo.cwd.join("questions/test-q-0123456789abcdef.md"),
                    REVIEW,
                )
                .expect("review");
            }
            repo
        }

        fn git(&self, args: &[&str]) {
            assert!(
                Command::new("git")
                    .current_dir(&self.cwd)
                    .args(args)
                    .status()
                    .expect("git")
                    .success()
            );
        }

        fn docket(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_docket"))
                .current_dir(&self.cwd)
                .env("HOME", &self.cwd)
                .env_remove("HC_TERMINAL_ID")
                .envs(super::support::sandbox(&self.cwd))
                .args(args)
                .output()
                .expect("docket")
        }

        fn files(dir: &Path) -> usize {
            fs::read_dir(dir).map_or(0, |entries| entries.count())
        }
    }

    #[test]
    fn follow_up_ticket_is_refused_while_results_wait() {
        let repo = Repo::new(true);
        let before = Repo::files(&repo.cwd.join("tickets"));
        let out = repo.docket(&[
            "new",
            "Show the delay cause",
            "--discovered-from",
            "test-1",
        ]);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("results waiting for the owner's review"), "{err}");
        assert_eq!(Repo::files(&repo.cwd.join("tickets")), before);
    }

    #[test]
    fn gap_question_is_refused_while_results_wait() {
        let repo = Repo::new(true);
        let before = Repo::files(&repo.cwd.join("questions"));
        let out = repo.docket(&[
            "question",
            "new",
            "--ticket",
            "test-1",
            "--title",
            "Which gaps?",
            "--kind",
            "confirm",
            "--ask",
            "File them?",
        ]);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("do not ask a second one"),
        );
        assert_eq!(Repo::files(&repo.cwd.join("questions")), before);
    }

    #[test]
    fn follow_up_is_allowed_when_no_review_is_open() {
        let repo = Repo::new(false);
        let body = "## For you\nSee the delay cause.\n## Why now\nOwner asked.\n## Touches\nDelays.\n## Leaves alone\nOther screens.\n## How to check\nOpen a departure.\n## Risk or cost\nLow.\n## Visual change\nNo\n";
        let out = repo.docket(&[
            "new",
            "Show the delay cause",
            "--discovered-from",
            "test-1",
            "--body",
            body,
        ]);
        assert!(out.status.success(), "{out:?}");
    }
}
