use super::graph_input::open_zoomed_graph;
use super::*;

fn at_full_size() -> (Session, tempfile::TempDir) {
    let (mut s, dir) = open_zoomed_graph(1198.);
    s.shell.update(&mut s.app, |shell, cx| {
        shell.graph.framing = crate::graph::Framing::Manual(crate::graph::Camera::default());
        cx.notify();
    });
    s.draw();
    (s, dir)
}

#[test]
fn unblocks_label_sits_whole_on_the_title_line() {
    let (mut s, _dir) = at_full_size();
    // harbour-ep1.4 blocks one card and also carries a long "Approved via" label.
    let card = s.bounds("harbour-ep1.4");
    let id = s.bounds("node harbour-ep1.4 id");
    let title = s.bounds("node harbour-ep1.4 title");
    let label = s.bounds("node harbour-ep1.4 unblocks");
    let reference = s.bounds("node harbour-ep1.1 id").size.width;
    assert!(
        id.size.width >= reference - px(1.),
        "ID was shortened to {:?}",
        id.size.width
    );
    assert!(
        label.top() >= id.bottom() - px(1.),
        "unblocks label is on the top line"
    );
    assert!(
        label.left() >= title.left() && label.right() <= card.right(),
        "unblocks label {label:?} is clipped by card {card:?}"
    );
    assert!(
        title.right() <= label.left() + px(1.),
        "title {title:?} runs under the label {label:?}"
    );
    assert!(
        card.right() - label.right() <= px(14.),
        "label is not at the right end of the title line"
    );
}

#[test]
fn unblocks_label_keeps_its_hide_rules() {
    let (mut s, _dir) = at_full_size();
    // Closed, and a card that blocks nothing: no label.
    assert!(!s.visible("node harbour-ep1.1 unblocks"));
    assert!(!s.visible("node harbour-ep1.11 unblocks"));
    // Narrow cards drop it.
    let (mut s, _dir) = open_zoomed_graph(658.);
    s.hit("Fit");
    assert!(!s.visible("node harbour-ep1.4 unblocks"));
}
