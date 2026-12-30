use super::*;
use std::time::Instant;

const FLOW: &str = "flowchart LR\n  A[Return arrives] --> B[Inspect item]\n";

fn open_document(source: &str) -> Session {
    let mut s = Session::sized(1000., 760.);
    fs::File::create(s.dir.path().join("alpha/builds/test-1.1/brief.md"))
        .expect("document fixture")
        .write_all(source.as_bytes())
        .expect("write document fixture");
    s.open_fixture_ticket("test-1.1");
    s.hit("brief.md");
    assert_eq!(s.state().screen, "Document");
    s
}

#[test]
fn mermaid_source_opens_below_the_drawing_without_replacing_it() {
    let mut s = open_document(&format!("```mermaid\n{FLOW}```\n"));
    s.draw();
    assert!(
        s.visible("Mermaid diagram 0"),
        "no diagram in the reader; targets: {:?}",
        s.app
            .update(|cx| cx.global::<Targets>().0.keys().cloned().collect::<Vec<_>>())
    );
    assert!(!s.visible("Mermaid source 0"));
    s.hit("Mermaid code 0");
    assert!(s.visible("Mermaid source 0"));
    assert!(s.bounds("Mermaid diagram 0").bottom() <= s.bounds("Mermaid source 0").top());
    assert_source_has_no_empty_last_row(&mut s, FLOW);
    s.hit("Mermaid code 0");
    assert!(!s.visible("Mermaid source 0"));
    assert!(s.visible("Mermaid diagram 0"));
}

#[test]
fn invalid_mermaid_shows_the_diagnostic_and_source_without_clicking() {
    let invalid = "flowchart LR\n  A[Return arrives] --> B[Inspect item\n";
    let mut s = open_document(&format!("```mermaid\n{invalid}```\n"));
    s.draw();
    assert!(s.visible("Couldn’t read this Mermaid diagram"));
    assert!(s.visible("Mermaid source 0"));
    assert!(!s.visible("Mermaid code 0"));
    assert!(!s.visible("Drawing stopped"));
    assert_source_has_no_empty_last_row(&mut s, invalid);
}

fn assert_source_has_no_empty_last_row(s: &mut Session, fence: &str) {
    let code = fence
        .strip_suffix('\n')
        .expect("fixture has a fence newline");
    s.app.update(|cx| {
        let rendered = &cx.global::<TextTargets>().0;
        assert!(
            rendered.contains_key(code),
            "rendered source has an extra final row"
        );
    });
}

#[test]
fn an_oversized_fence_offers_source_without_a_drawing() {
    let source = "  A --> B\n".repeat(4_000);
    let mut s = open_document(&format!("```mermaid\nflowchart TD\n{source}```\n"));
    assert!(s.visible("Diagram is too large to draw"));
    assert!(!s.visible("Drawing diagram…"));
    s.hit("Mermaid code 0");
    assert!(s.visible("Mermaid source 0"));
    assert!(s.visible("Diagram is too large to draw"));
}

#[test]
fn document_reader_draws_state_and_sequence_fences_beside_plain_code() {
    let mut s = open_document(concat!(
        "```text\nstill plain code\n```\n\n",
        "```mermaid\nstateDiagram-v2\n  [*] --> Depot\n  Depot --> Courier: Pickup\n```\n\n",
        "```mermaid\nsequenceDiagram\n  Depot->>Courier: Pickup\n```\n",
    ));
    s.draw();
    s.draw();
    assert!(s.visible("code block"));
    assert!(!s.visible("Mermaid code 0"));
    assert!(s.visible("Mermaid diagram 1"));
    assert!(s.visible("Mermaid diagram 2"));
}

#[test]
fn the_design_pack_draws_its_state_charts_and_actor_sequence() {
    let pack = include_str!("mermaid_design_pack.fixture");
    for (index, source) in pack.split("```mermaid\n").skip(1).enumerate() {
        let mut s = open_document(&format!("```mermaid\n{source}"));
        // The drawing is made on a background thread: redraw until it lands.
        let started = Instant::now();
        s.draw();
        while !s.visible("Mermaid diagram 0") && started.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(20));
            s.draw();
        }
        assert!(
            s.visible("Mermaid diagram 0"),
            "design pack fence {index} did not draw"
        );
    }
}
