use super::sample_with;
use crate::pulls::tests::stub;
use std::{env, fs, io::Write, time::SystemTime};

const DATA: [super::Epic<'static>; 6] = {
    let mut data = super::DATA;
    data[0].0 = "q4a";
    data[1].0 = "dnc.37";
    data[1].1 = "Search archived projects";
    data[1].2 = "rrbdw";
    data[1].3[0] = "Include archived notes in offline search results";
    data[1].3[4] = "Index archived projects in the background";
    data[3].1 = "Review notifications";
    data[5].1 =
        "Keep keyboard focus on the last active project when switching between remote workspaces";
    data[5].2 = "ddwdd";
    data
};

fn proposal(id: &str, text: String) -> String {
    if id != "docket-dnc.37.17" {
        return text;
    }
    text.replace("Find archived notes.","Find notes from archived projects without reopening them or connecting to the server.")
        .replace("Search skips them.","Archiving a project removes its notes from search. That hides past decisions when you need them during a review.")
        .replace("Search index.","Keep archived notes in the local index. Mark each result with the project it came from.")
        .replace("Sorting.","The project picker still hides archived projects. Search results keep their current order.")
        .replace("Search for an archived note and see it.","Archive a project, go offline and search for a phrase from one of its notes.")
        .replace("Larger index.","The local index takes more disk space.")
}

fn fakes() {
    let dir = env::temp_dir();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    writeln!(
        fs::File::create_new(dir.join("when")).unwrap(),
        "{}",
        now.saturating_sub(300_000)
    )
    .unwrap();
    stub(
        &dir,
        r#"
read -r root < "$TMPDIR/root"
read -r when < "$TMPDIR/when"
case "$1 $2" in
 'ls --all') echo '{"terminals":[{"address":"t38","state":"finished"}]}' ;;
 'ls --json')
   printf '{"terminals":[{"address":"t44","state":"live"}'
   for n in 41 42 43 45 46; do
     test "$n" != 41 || test ! -f "$TMPDIR/lost" || continue
     test "$n" != 42 || test ! -f "$TMPDIR/absent" || continue
     test "$n" != 46 || test -f "$TMPDIR/started" || continue
     printf ',{"address":"t%s","state":"live"}' "$n"
   done
   echo ']}' ;;
 'get t38') echo '{"address":"t38","state":"finished","cwd":"'"$root"'","labels":{"role":"coordinator","scope":"docket-k6f"},"exit_code":129,"finished_ms":'"$when"'}' ;;
 'get '*)
   labels='"role":"coordinator"'
   case "$2" in
     t41) labels="$labels,"'"scope":"docket-dnc.37"' ;;
     t43|t45) labels="$labels,"'"scope":"docket-m8p"' ;;
     t44) labels='"role":"owner-chat"' ;;
     t46) read -r scope < "$TMPDIR/started"; labels="$labels,\"scope\":\"$scope\"" ;;
   esac
   echo '{"address":"'"$2"'","state":"live","cwd":"'"$root"'","labels":{'"$labels"'},"foreground":{"name":"pi"},"status":{"app":"pi","state":"idle"}}' ;;
 *) exit 1 ;;
esac"#,
    );
    fs::rename(dir.join("gh"), dir.join("hc")).unwrap();
    stub(
        &dir,
        r#"
echo "$*" > "$TMPDIR/action"
read -r root < "$TMPDIR/root"
test "$1" = "$root" && test "$2" = --scope && test "$4" = --focus || exit 1
name="${root##*/}-$3"
case "$3:$#" in
 docket-dnc.37:6) test "$5 $6" = '--expect t41' || exit 1; echo "$name: focused t41"; exit 0 ;;
 docket-k6f:4) echo "$name: last coordinator t38 ended by hang-up at 2026-12-16T21:22:00-05:00"; echo "$name: resumed t38 at t46" ;;
 docket-v2z:4) echo "$name: started at t46" ;;
 *) exit 1 ;;
esac
echo "$3" > "$TMPDIR/started""#,
    );
    fs::rename(dir.join("gh"), dir.join("launcher")).unwrap();
}

#[test]
fn board_epic_coordinator_still_starts_resumes_and_focuses() {
    if !crate::input_tests::wake::isolated_case(
        "board-epic-coordinator",
        "input_tests::board_lanes::initline::board_epic_coordinator_still_starts_resumes_and_focuses",
    ) {
        return;
    }
    fakes();
    let mut s = sample_with(1198., false, &DATA, 900., proposal);
    let root = s.dir.path().join("docket");
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    writeln!(
        fs::File::create(env::temp_dir().join("root")).unwrap(),
        "{}",
        root.display()
    )
    .unwrap();
    s.shell.update(&mut s.app, |shell, _| {
        let model = shell.model.as_mut().unwrap();
        model.routing.repos = vec![root.clone()];
        model.routing.coordinator_start = Some("launcher".into());
        model.refresh_routes().unwrap();
        shell.select_home().unwrap();
    });
    for (id, verb, expect) in [
        ("docket-dnc.37", "Focus", " --expect t41"),
        ("docket-k6f", "Resume", ""),
        ("docket-v2z", "Start", ""),
    ] {
        s.shell.update(&mut s.app, |shell, _| {
            shell.restore_home_epic(Some(&(root.clone(), id.into())));
            shell.model.as_mut().unwrap().refresh_routes().unwrap();
        });
        s.draw();
        s.bounds(&format!("{verb} epic coordinator"));
        s.hit("scope action");
        s.draw();
        assert_eq!(
            fs::read_to_string(env::temp_dir().join("action")).unwrap(),
            format!("{} --scope {id} --focus{expect}\n", root.display())
        );
        s.bounds("Focus epic coordinator");
        if verb != "Focus" {
            fs::remove_file(env::temp_dir().join("started")).unwrap();
        }
    }
}
