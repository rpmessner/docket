//! Read models only. No checkout paths or mutable ticket handles in a row.
use super::{Section, actions::digest};
use crate::{Repository, Ticket, graph};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io::Read, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TicketRow {
    pub approved_by: Option<String>,
    pub backlogged: Option<bool>,
    pub complete: Option<bool>,
    pub id: String,
    pub title: String,
    pub body: String,
    pub status: String,
    pub priority: u8,
    pub ticket_type: String,
    pub stage: Option<String>,
    pub labels: Vec<String>,
    pub parent: Option<String>,
    pub graph_position: Option<(usize, usize)>,
    pub blocked_by: Vec<String>,
    pub related: Vec<String>,
    pub supersedes: Vec<String>,
    pub discovered_from: Option<String>,
    pub foreign: Vec<ForeignEdge>,
    pub created: String,
    pub closed: Option<String>,
    pub close_reason: Option<String>,
    pub today: String,
    pub age_days: i32,
    pub last_commit: Option<String>,
    pub last_note: Option<String>,
    pub status_since: Option<String>,
    pub effective_idle_days: Option<i32>,
    pub idle_basis: Option<String>,
    pub state: String,
    pub stale_claim: bool,
    pub documents: Option<Vec<Document>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ForeignEdge {
    pub id: String,
    pub title: Option<String>,
    pub status: Option<String>,
    pub unavailable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentRequest {
    pub v: u32,
    pub read: String,
    pub store: String,
    pub project: String,
    pub target: String,
    pub document: String,
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DocumentReply {
    pub v: u32,
    pub store: String,
    pub as_of: String,
    pub detail: Detail,
    pub next: (),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Detail {
    pub kind: String,
    pub text: Option<String>,
    pub bytes: (),
    pub error: Option<String>,
}

fn read(root: &Path, ticket: &Ticket, name: &str) -> std::io::Result<(String, String)> {
    let relative = format!("builds/{}/{name}", ticket.id);
    let file = docket_platform::open_beneath(root, Path::new(&relative))?;
    let mut text = String::new();
    file.take(1_048_577).read_to_string(&mut text)?;
    if text.len() > 1_048_576 {
        return Err(std::io::Error::other("Document exceeds 1 MiB"));
    }
    let version = digest(&(root, ticket, name, &text))?;
    Ok((version, text))
}

impl DocumentRequest {
    /// Re-list the offered files and return exactly the bytes we versioned.
    #[must_use]
    pub fn reply(&self, store: String, repo: Option<&Repository>) -> DocumentReply {
        let (text, error) = match self.resolve(&store, repo) {
            Ok(text) => (Some(text), None),
            Err(reason) => (None, Some(reason.into())),
        };
        DocumentReply {
            v: 1,
            store,
            as_of: super::now(),
            next: (),
            detail: Detail {
                kind: "document".into(),
                bytes: (),
                error,
                text,
            },
        }
    }

    fn resolve(&self, store: &str, repo: Option<&Repository>) -> Result<String, &'static str> {
        const MISSING: &str = "Document unavailable";
        let repo = repo.ok_or(MISSING)?;
        if self.v != 1
            || self.read != "detail"
            || self.store != store
            || repo.root.to_str() != Some(&self.project)
        {
            return Err(MISSING);
        }
        let ticket = repo.get(&self.target).ok_or(MISSING)?;
        if !graph::drawer_documents(&repo.root, &ticket.id)
            .is_ok_and(|names| names.contains(&self.document))
        {
            return Err(MISSING);
        }
        let (version, text) = read(&repo.root, ticket, &self.document).map_err(|_error| MISSING)?;
        if version != self.version {
            return Err("Document or ticket changed. Refresh and reopen it.");
        }
        Ok(text)
    }
}

#[must_use]
pub fn tickets(repo: &Repository, live: Option<&BTreeSet<String>>) -> Section<TicketRow> {
    use crate::ages::IdleBasis;
    let today = crate::status::today();
    let ages = repo.ages_with_live(&today, None, None, live);
    let Ok(ages) = ages else {
        return Section::new(Err("Check ticket dates"));
    };
    let mut positions = std::collections::BTreeMap::new();
    if let Ok(graph) = graph::build(repo, None, live) {
        for node in graph.epics.into_iter().flat_map(|epic| epic.nodes) {
            positions.insert(&node.ticket.id, (node.layer, node.row));
        }
    }
    let rows = ages
        .into_iter()
        .map(|age| {
            let t = age.ticket;
            let documents = graph::drawer_documents(&repo.root, &t.id).map_or(None, |names| {
                Some(
                    names
                        .into_iter()
                        .map(|name| Document {
                            version: read(&repo.root, t, &name)
                                .map_or(None, |(version, _)| Some(version)),
                            name,
                        })
                        .collect(),
                )
            });
            TicketRow {
                approved_by: repo.go_source(&t.id).map(|source| source.id.clone()),
                backlogged: Some(t.is_backlogged()),
                complete: Some(crate::work_approval::check(t).gaps.is_empty()),
                id: t.id.clone(),
                title: t.title.clone(),
                body: t.body.clone(),
                status: t.status().as_str().into(),
                priority: t.priority,
                ticket_type: t.ticket_type.as_str().into(),
                stage: t.stage.clone(),
                labels: t.labels.clone(),
                parent: t.parent.clone(),
                graph_position: positions.get(&t.id).copied(),
                blocked_by: t.blocked_by.clone(),
                related: t.related.clone(),
                supersedes: t.supersedes.clone(),
                discovered_from: t.discovered_from.clone(),
                foreign: t
                    .foreign_blockers
                    .values()
                    .map(|edge| ForeignEdge {
                        id: edge.id.clone(),
                        title: edge.title.clone(),
                        status: edge.status.map(|s| s.as_str().into()),
                        unavailable: edge.error.is_some(),
                    })
                    .collect(),
                created: t.created.clone(),
                closed: t.closed.clone(),
                close_reason: t.close_reason.clone(),
                today: today.clone(),
                age_days: age.age_days,
                last_commit: age.last_commit,
                last_note: age.last_note.map(str::to_owned),
                status_since: age.status_since,
                effective_idle_days: age.effective_idle_days,
                idle_basis: age.idle_basis.map(|basis| {
                    match basis {
                        IdleBasis::Commit => "commit",
                        IdleBasis::Note => "note",
                        IdleBasis::Created => "created",
                    }
                    .into()
                }),
                state: match graph::state(repo, t, live) {
                    graph::State::Blocked => "blocked",
                    graph::State::Ready | graph::State::Stalled => "ready",
                    graph::State::Building => "building",
                    graph::State::Closed => "closed",
                }
                .into(),
                stale_claim: graph::stale_claim(t, live),
                documents,
            }
        })
        .collect();
    Section::new(Ok(rows))
}
