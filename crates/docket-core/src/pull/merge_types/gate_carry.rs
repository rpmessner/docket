use super::super::carry::{GitGraph, Graph, NoCarry, carry};
use std::{ffi::OsStr, io, path::Path};

// sk-mar: a base merge may carry a gate only with the tested tree intact. The
// one later commit closeout may add copies the publish documents, not code.
pub(in crate::pull) fn gate_carries(
    graph: &mut GitGraph,
    head: &str,
    tested: &str,
    ticket: &str,
) -> io::Result<bool> {
    let published = graph.commit(head)?;
    let (merged, tree) = if let [parent] = published.parents.as_slice() {
        let subject = format!("docs({ticket}): publish change documents");
        if graph.subject(head)? != subject {
            return Ok(false);
        }
        let paths = graph.changed(parent, head)?;
        if paths.is_empty() || !paths.iter().all(|path| publish_document(path)) {
            return Ok(false);
        }
        (parent.as_str(), graph.commit(parent)?.tree)
    } else {
        (head, published.tree)
    };
    if graph.commit(tested)?.tree != tree {
        return Ok(false);
    }
    if merged == tested {
        return Ok(true);
    }
    match carry(graph, merged, |oid| oid == tested, || false) {
        Ok(_) => Ok(true),
        Err(NoCarry::Unreadable) => Err(io::Error::other("cannot read the gate carry chain")),
        Err(_) => Ok(false),
    }
}

// closeout.py's build_records copies ticket Markdown and documents under a build
// directory. Loop records, evidence, the gates record and gate-failure logs ride
// separately.
fn publish_document(path: &str) -> bool {
    let mut parts = path.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("tickets"), Some(file), None) => {
            Path::new(file).extension() == Some(OsStr::new("md"))
        }
        (Some("builds"), Some(_ticket), Some(file)) => {
            !(matches!(file, "evidence" | "loop.md" | "gates.json")
                || (file.starts_with("gate-fail-")
                    && Path::new(file).extension() == Some(OsStr::new("log"))))
        }
        _ => false,
    }
}
