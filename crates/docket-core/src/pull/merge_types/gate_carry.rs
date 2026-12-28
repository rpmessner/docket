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
    let Some((merged, tree)) = published_head(graph, head, ticket)? else {
        return Ok(false);
    };
    if graph.commit(tested)?.tree != tree {
        return Ok(false);
    }
    if merged == tested {
        return Ok(true);
    }
    match carry(graph, &merged, |oid| oid == tested, || false) {
        Ok(_) => Ok(true),
        Err(NoCarry::Unreadable) => Err(io::Error::other("cannot read the gate carry chain")),
        Err(_) => Ok(false),
    }
}

/// The nearest recorded head whose gate (pass or fail) carries to this head.
pub(in crate::pull) fn carried_gate_head(
    graph: &mut GitGraph,
    head: &str,
    ticket: &str,
    recorded: impl Fn(&str) -> bool,
) -> io::Result<Option<String>> {
    let Some((merged, tree)) = published_head(graph, head, ticket)? else {
        return Ok(None);
    };
    let tested = if recorded(&merged) {
        merged.clone()
    } else {
        match carry(graph, &merged, recorded, || false) {
            Ok(carried) => carried.approved_head,
            Err(NoCarry::Unreadable) => {
                return Err(io::Error::other("cannot read the gate carry chain"));
            }
            Err(_) => return Ok(None),
        }
    };
    Ok((graph.commit(&tested)?.tree == tree).then_some(tested))
}

fn published_head(
    graph: &mut GitGraph,
    head: &str,
    ticket: &str,
) -> io::Result<Option<(String, String)>> {
    let published = graph.commit(head)?;
    if let [parent] = published.parents.as_slice() {
        let subject = format!("docs({ticket}): publish change documents");
        if graph.subject(head)? != subject {
            return Ok(None);
        }
        let paths = graph.changed(parent, head)?;
        if paths.is_empty() || !paths.iter().all(|path| publish_document(path)) {
            return Ok(None);
        }
        return Ok(Some((parent.clone(), graph.commit(parent)?.tree)));
    }
    Ok(Some((head.to_owned(), published.tree)))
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
            !(matches!(
                file,
                "evidence" | "loop.md" | "gates.json" | "gate-results.json"
            ) || (file.starts_with("gate-fail-")
                && Path::new(file).extension() == Some(OsStr::new("log"))))
        }
        _ => false,
    }
}
