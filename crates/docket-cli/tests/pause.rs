mod fixtures;
mod support;

#[cfg(test)]
mod tests {
    use docket_core::pause::Pause;
    use serde::{Deserialize, de::DeserializeOwned};
    use std::{
        fs,
        io::Write,
        path::Path,
        process::{Command, Output},
    };

    fn run(root: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(root)
            .envs(super::support::sandbox(root))
            .args(args)
            .arg("--json")
            .output()
            .unwrap()
    }

    fn command(root: &Path, args: &[&str]) -> Vec<u8> {
        let result = run(root, args);
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8(result.stderr).unwrap()
        );
        result.stdout
    }

    fn read<T: DeserializeOwned>(root: &Path, args: &[&str]) -> T {
        serde_json::from_slice(&command(root, args)).unwrap()
    }

    fn init(root: &Path, prefix: &str) {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        command(root, &["init", "--prefix", prefix]);
    }

    #[derive(Deserialize)]
    struct Id {
        id: String,
    }

    fn new(root: &Path, options: &[&str]) -> String {
        let mut args = vec!["new", "Work", "--body", super::fixtures::proposal()];
        args.extend_from_slice(options);
        let Id { id } = read(root, &args);
        // Imported open work can be undecided without being in Backlog.
        let path = root.join("tickets").join(format!("{id}.md"));
        let text = fs::read_to_string(&path).unwrap();
        fs::File::create(path)
            .unwrap()
            .write_all(text.replace("status: deferred", "status: open").as_bytes())
            .unwrap();
        id
    }

    fn assert_owner_only(refused: &Output) {
        assert!(!refused.status.success());
        let reply: std::collections::BTreeMap<String, String> =
            serde_json::from_slice(&refused.stdout).unwrap();
        assert_eq!(reply["code"], "owner_only");
    }

    #[test]
    fn owner_can_pause_and_resume_unapproved_work_without_changing_the_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root, "app");
        let id = new(root, &[]);
        let before = command(root, &["show", &id]);
        assert_owner_only(&run(root, &["pause", &id]));
        let file = root.join(".git/docket/pause").join(&id);
        assert!(!file.exists());
        let paused: Pause = read(root, &["pause", &id, "--owner"]);
        assert_eq!(paused.ticket, id);
        assert_eq!(paused.by, docket_core::pause::Owner::Owner);
        assert_eq!(command(root, &["show", &id]), before);
        assert_owner_only(&run(root, &["resume", &id]));
        assert!(file.exists());
        command(root, &["resume", &id, "--owner"]);
        assert!(!file.exists());
        assert_eq!(command(root, &["show", &id]), before);
    }

    #[derive(Deserialize)]
    struct First {
        place: Option<usize>,
        total: Option<usize>,
        resumed: bool,
    }

    fn first(root: &Path, id: &str, movement: &str) -> First {
        read(root, &["first", id, movement, "--owner"])
    }

    #[test]
    fn first_is_owner_order_across_projects_and_keeps_approval() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let other = root.join("other");
        fs::create_dir(&other).unwrap();
        init(root, "app");
        init(&other, "other");
        let a = new(root, &[]);
        let b = new(&other, &[]);
        let before = command(root, &["show", &a]);
        assert_owner_only(&run(root, &["first", &a, "add"]));
        assert_eq!(first(root, &a, "add").place, Some(1));
        let added: First =
            serde_json::from_slice(&command_in(&other, root, &["first", &b, "add", "--owner"]))
                .unwrap();
        assert_eq!((added.place, added.total), (Some(2), Some(2)));
        assert_eq!(first(root, &a, "later").place, Some(2));
        assert_eq!(first(root, &a, "earlier").place, Some(1));
        assert_eq!(first(root, &a, "remove").place, None);
        assert_eq!(command(root, &["show", &a]), before);
    }

    fn command_in(checkout: &Path, sandbox: &Path, args: &[&str]) -> Vec<u8> {
        let output = Command::new(env!("CARGO_BIN_EXE_docket"))
            .current_dir(checkout)
            .envs(super::support::sandbox(sandbox))
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8(output.stderr).unwrap()
        );
        output.stdout
    }

    #[test]
    fn first_clears_direct_pause_and_only_exempts_the_listed_child_from_epic_pause() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root, "app");
        let epic = new(root, &["--type", "epic"]);
        let child = new(root, &["--parent", &epic]);
        let sibling = new(root, &["--parent", &epic]);
        command(root, &["go", &child, "--owner"]);
        let before = command(root, &["show", &child]);
        command(root, &["pause", &child, "--owner"]);
        command(root, &["pause", &epic, "--owner"]);
        let added = first(root, &child, "add");
        assert!(added.resumed);
        assert!(ready(root, &child).pause.is_none());
        assert_eq!(ready(root, &sibling).pause.unwrap().ticket, epic);
        command(root, &["pause", &child, "--owner"]);
        assert!(
            !run(root, &["first", &child, "remove", "--owner"])
                .status
                .success()
        );
        assert_eq!(ready(root, &child).pause.unwrap().ticket, child);
        assert_eq!(command(root, &["show", &child]), before);
    }

    #[test]
    fn a_pause_until_a_foreign_ticket_or_epic_closes_ends_without_new_approval() {
        let local = tempfile::tempdir().unwrap();
        let foreign = tempfile::tempdir().unwrap();
        let root = local.path();
        let other = foreign.path();
        init(root, "app");
        init(other, "other");
        fs::create_dir_all(root.join("docket")).unwrap();
        writeln!(
            fs::File::create_new(root.join("docket/config.toml")).unwrap(),
            "repos = [{root:?}, {other:?}]"
        )
        .unwrap();
        for kind in ["task", "epic"] {
            let id = new(root, &[]);
            command(root, &["go", &id, "--owner"]);
            let until = new(other, &["--type", kind]);
            command(root, &["pause", &id, "--until", &until, "--owner"]);
            assert_eq!(
                ready(root, &id).pause.unwrap().until.as_deref(),
                Some(until.as_str())
            );
            command(other, &["close", &until, "--reason", "Done"]);
            let resumed = ready(root, &id);
            assert_eq!(resumed.pickup, "unclaimed");
            assert!(resumed.pause.is_none());
            assert!(!root.join(".git/docket/pause").join(&id).exists());
        }
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Ready {
        id: String,
        pickup: String,
        pause: Option<Pause>,
    }
    #[derive(Deserialize)]
    struct Stalled {
        tickets: Vec<StalledTicket>,
    }
    #[derive(Deserialize)]
    struct StalledTicket {
        id: String,
        accounted: Accounted,
        pause: Option<Pause>,
    }
    #[derive(Deserialize)]
    struct Accounted {
        kind: String,
    }

    fn ready(root: &Path, id: &str) -> Ready {
        let rows: Vec<Ready> = read(root, &["ready", "--go"]);
        rows.into_iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("{id} missing from ready --go"))
    }

    #[test]
    fn pausing_an_epic_accounts_for_ready_blocked_unapproved_and_later_children() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root, "app");
        let epic = new(root, &["--type", "epic"]);
        let first = new(root, &["--parent", &epic]);
        let prerequisite = new(root, &[]);
        let blocked = new(root, &["--parent", &epic, "--blocked-by", &prerequisite]);
        let unapproved = new(root, &["--parent", &epic]);
        for id in [&first, &blocked] {
            command(root, &["go", id, "--owner"]);
        }
        command(root, &["pause", &epic, "--owner"]);
        let later = new(root, &["--parent", &epic]);
        let stalled: Stalled = read(root, &["stalled"]);
        for id in [&first, &blocked, &unapproved, &later] {
            let row = ready(root, id);
            assert_eq!(row.pickup, "paused");
            assert_eq!(row.pause.unwrap().ticket, epic);
            let report = stalled.tickets.iter().find(|row| &row.id == id).unwrap();
            assert_eq!(report.accounted.kind, "paused");
            assert_eq!(report.pause.as_ref().unwrap().ticket, epic);
        }
        assert_eq!(
            read::<Vec<Ready>>(root, &["ready", "--go", "--unclaimed"]),
            []
        );
        command(root, &["close", &prerequisite, "--reason", "Done"]);
        assert_eq!(ready(root, &blocked).pickup, "paused");
        command(root, &["resume", &epic, "--owner"]);
        for id in [&first, &blocked] {
            assert_eq!(ready(root, id).pickup, "unclaimed");
        }
    }

    #[test]
    fn moving_to_backlog_ends_the_pause_before_a_new_approval() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init(root, "app");
        let id = new(root, &[]);
        command(root, &["go", &id, "--owner"]);
        command(root, &["pause", &id, "--owner"]);
        command(root, &["triage", &id, "park", "--owner"]);
        command(root, &["go", &id, "--owner"]);
        assert_eq!(ready(root, &id).pickup, "unclaimed");
        assert!(!root.join(".git/docket/pause").join(&id).exists());
    }
}
