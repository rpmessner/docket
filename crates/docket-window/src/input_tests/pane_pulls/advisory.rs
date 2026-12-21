use super::*;

#[test]
fn advisory_checks() {
    if !wake::isolated_case(
        "advisory_checks",
        "input_tests::pane_pulls::advisory::advisory_checks",
    ) {
        return;
    }
    let run = "https://github.com/demo/alpha/actions/runs/8";
    for width in [658_u16, 1198] {
        for case in ["warn", "both", "running"] {
            let mut s = Session::sized(f32::from(width), 850.);
            let (store, _) = s.ask(None);
            let root = s.dir.path().join("alpha");
            writeln!(
                fs::File::create(root.join("docket.toml")).unwrap(),
                "prefix = 'test'\nadvisory_checks = ['mac']"
            )
            .unwrap();
            let config = s.dir.path().join("config.toml");
            writeln!(
                fs::File::create_new(&config).unwrap(),
                "repos = [{root:?}, {:?}]\n[coordinators]\n{root:?} = 't99'",
                s.dir.path().join("beta")
            )
            .unwrap();
            let mac = if case == "running" {
                r#""status":"IN_PROGRESS""#
            } else {
                r#""status":"COMPLETED","conclusion":"FAILURE""#
            };
            let linux = if case == "both" { "FAILURE" } else { "SUCCESS" };
            let sample = SAMPLE.replace("Rebuild index", "Keep the selected route in view")
                .replace(r#""body":"""#, &format!(r#""body":"The map now centers on your last route. Fixture: {case}.""#))
                .replace("Tests", "Linux").replace("SUCCESS", linux)
                .replace("[{\"__typename\"", &format!(r#"[{{"name":"mac","detailsUrl":"https://github.com/demo/alpha/actions/runs/8",{mac}}},{{"__typename""#));
            stub(
                s.dir.path(),
                &format!("case \"$PWD\" in */beta) echo '[]';; *) printf '%s' '{sample}';; esac"),
            );
            wake::install(&mut s, Model::read(&config));
            s.draw();
            s.hit("Project picker");
            s.hit("All projects");
            if s.visible("Decisions") {
                s.hit("Decisions");
            }
            s.reveal("Pull requests", "›");
            s.hit("Pull requests");
            s.draw();
            assert_eq!(s.visible("Linux run"), case == "both");
            capture(&mut s, width.into(), &format!("{case}-list"));
            let outcome = s.bounds("mac outcome");
            assert!(outcome.right() <= s.bounds("mac run").left());
            let name = s.bounds("mac name");
            assert!(name.right() <= outcome.left() || name.bottom() <= outcome.top());
            s.hit("mac run");
            assert_eq!(s.state().recorded_open.as_deref(), Some(run));
            // The center can be the run link, not the row.
            let bounds = s.bounds("Pull alpha #7");
            s.click(
                (bounds.left() + px(24.)).into(),
                (bounds.top() + px(18.)).into(),
            );
            s.draw();
            capture(&mut s, width.into(), &format!("{case}-card"));
            assert!(s.visible("mac run"));
            assert_eq!(s.visible("Linux run"), case == "both");
            assert_eq!(s.visible("Approve"), case != "both");
            assert_eq!(s.visible("advisory notified"), case != "running");
            if case == "warn" {
                s.hit("Approve");
                assert_approved(&store, ALPHA_PULL, HEAD);
            }
        }
    }
}
