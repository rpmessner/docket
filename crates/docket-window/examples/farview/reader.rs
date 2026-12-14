use docket_core::question::{Question, State};
use serde::{Deserialize, Serialize};
use std::{process::Command, thread, time::Instant};

pub(super) const TABS: [&str; 3] = ["Go", "Questions", "Pull requests"];
const COMMANDS: [&[&str]; 3] = [
    &["docket", "stalled", "--json"],
    &["docket", "question", "ls", "--json"],
    &[
        "gh",
        "pr",
        "list",
        "--state",
        "open",
        "--limit",
        "1000",
        "--json",
        "number,title,url,isDraft,baseRefName,headRefName,body",
    ],
];

pub(super) fn exec(machine: &str, repo: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("hc")
        .args([
            "exec",
            "--on",
            machine,
            "--cwd",
            repo,
            "--timeout",
            "15",
            "--json",
            "--",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("Cannot start hc: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "Herdr failed ({}). Check the machine connection.",
            output.status
        ));
    }
    Ok(output.stdout)
}

#[derive(Deserialize)]
struct Reply {
    code: Option<i32>,
    ms: u64,
    timed_out: bool,
    truncated: bool,
    stdout: String,
}

#[derive(Serialize)]
struct Timing {
    command: String,
    wall_ms: u128,
    far_ms: Option<u64>,
}
#[derive(Serialize)]
pub(super) struct Sample {
    pub total_ms: u128,
    commands: [Timing; 3],
    success: bool,
}

// Standard padded base64 from hc. Reject incomplete groups, bad alphabet and noncanonical padding.
fn decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    let mut bits = 0_u32;
    let mut count = 0_u32;
    let data = text.trim_end_matches('=');
    if !text.len().is_multiple_of(4) || text.len().saturating_sub(data.len()) > 2 {
        return None;
    }
    for c in data.bytes() {
        let digit = u32::from((0_u8..64).zip(ALPHABET).find(|(_, b)| **b == c)?.0);
        bits = bits << 6 | digit;
        count = count.saturating_add(6);
        if count >= 8 {
            count = count.saturating_sub(8);
            bytes.push((bits >> count).to_le_bytes().first().copied()?);
            bits &= (1_u32 << count).saturating_sub(1);
        }
    }
    (bits == 0 && count < 6).then_some(bytes)
}

fn unpack(raw: &[u8], timing: &mut Timing) -> Result<Vec<u8>, String> {
    let r: Reply =
        serde_json::from_slice(raw).map_err(|e| format!("Invalid Herdr response: {e}"))?;
    timing.far_ms = Some(r.ms);
    if r.timed_out {
        return Err("Remote command timed out".into());
    }
    if r.truncated {
        return Err("Remote response was truncated".into());
    }
    if r.code != Some(0) {
        return Err(r.code.map_or_else(
            || "Remote command stopped".into(),
            |code| format!("Remote command exited {code}"),
        ));
    }
    decode(&r.stdout).ok_or_else(|| "Invalid base64 from Herdr".into())
}

pub(super) type Pages = [Vec<Card>; 3];
#[derive(Clone)]
pub(super) struct Card {
    pub title: String,
    pub detail: String,
}

pub(super) fn read(
    run: impl Fn(&[&str]) -> Result<Vec<u8>, String> + Sync,
) -> (Result<Pages, String>, Sample) {
    let start = Instant::now();
    let results = thread::scope(|s| {
        let run = &run;
        let jobs = COMMANDS.map(|args| {
            s.spawn(move || {
                let began = Instant::now();
                let raw = run(args);
                let mut timing = Timing {
                    command: args.join(" "),
                    wall_ms: began.elapsed().as_millis(),
                    far_ms: None,
                };
                let result = raw.and_then(|r| unpack(&r, &mut timing));
                (result, timing)
            })
        });
        jobs.map(|job| {
            job.join().unwrap_or_else(|_| {
                (
                    Err("Reader stopped".into()),
                    Timing {
                        command: "unknown".into(),
                        wall_ms: start.elapsed().as_millis(),
                        far_ms: None,
                    },
                )
            })
        })
    });
    let [(go, a), (questions, b), (pulls, c)] = results;
    let pages = (|| {
        Ok([
            parse(go, go_cards, "Go")?,
            parse(questions, question_cards, "Questions")?,
            parse(pulls, pull_cards, "Pull requests")?,
        ])
    })();
    let sample = Sample {
        total_ms: start.elapsed().as_millis(),
        commands: [a, b, c],
        success: pages.is_ok(),
    };
    (pages, sample)
}

fn parse<T: serde::de::DeserializeOwned>(
    raw: Result<Vec<u8>, String>,
    cards: fn(T) -> Vec<Card>,
    name: &str,
) -> Result<Vec<Card>, String> {
    raw.and_then(|bytes| {
        serde_json::from_slice(&bytes)
            .map(cards)
            .map_err(|e| format!("Invalid data: {e}"))
    })
    .map_err(|e| format!("{name}: {e}"))
}

#[derive(Deserialize)]
struct Go {
    tickets: Vec<Ticket>,
    skipped: Vec<String>,
}
#[derive(Deserialize)]
struct Ticket {
    id: String,
    title: String,
    accounted: Progress,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Progress {
    Building { terminal: String },
    Asked { id: String },
    Held { reason: String },
    InReview { pull: u64 },
    BlockedBy { ticket: String, reason: String },
    Stalled { root: String, why: String },
}
fn go_cards(go: Go) -> Vec<Card> {
    let mut rows = Vec::new();
    if !go.skipped.is_empty() {
        rows.push(Card {
            title: "Incomplete progress information".into(),
            detail: go.skipped.join("\n"),
        });
    }
    rows.extend(go.tickets.into_iter().map(|t| Card {
        title: format!("{} · {}", t.id, t.title),
        detail: match t.accounted {
            Progress::Building { terminal } => format!("Building · {terminal}"),
            Progress::Asked { id } => format!("Waiting on owner · {id}"),
            Progress::Held { reason } => format!("Held · {reason}"),
            Progress::InReview { pull } => format!("In review · #{pull}"),
            Progress::BlockedBy { ticket, reason } => format!("Blocked by {ticket} · {reason}"),
            Progress::Stalled { root, why } => format!("Stalled · {root} · {why}"),
        },
    }));
    rows
}
fn question_cards(items: Vec<Question>) -> Vec<Card> {
    items
        .into_iter()
        .filter(|q| matches!(q.header.status, State::Open | State::SetAside))
        .map(|q| {
            let h = q.header;
            let mut lines = vec![
                format!(
                    "{} · {:?} · {:?}",
                    h.ticket.or(h.pull).unwrap_or(h.id),
                    h.kind,
                    h.status
                ),
                q.ask,
            ];
            if !h.options.is_empty() {
                lines.push(format!("Options: {}", h.options.join(" · ")));
            }
            if let Some(r) = h.recommendation {
                lines.push(format!("Recommended: {r}"));
            }
            lines.extend(q.evidence);
            Card {
                title: h.title,
                detail: lines.join("\n"),
            }
        })
        .collect()
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    number: u64,
    title: String,
    url: String,
    is_draft: bool,
    base_ref_name: String,
    head_ref_name: String,
    body: String,
}
fn pull_cards(items: Vec<Pull>) -> Vec<Card> {
    items
        .into_iter()
        .map(|p| Card {
            title: format!(
                "#{} · {}{}",
                p.number,
                if p.is_draft { "Draft · " } else { "" },
                p.title
            ),
            detail: format!(
                "{} → {}\n{}\n\n{}",
                p.head_ref_name,
                p.base_ref_name,
                p.url,
                p.body.trim()
            ),
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    #[test]
    fn rejects_bad_replies_even_with_successful_transport() {
        for (field, reason) in [
            ("\"code\":2", "exited 2"),
            ("\"timed_out\":true", "timed out"),
            ("\"truncated\":true", "truncated"),
            ("\"stdout\":\"@@==\"", "base64"),
            ("\"stdout\":\"e30=\"", "Invalid data"),
        ] {
            let (pages, sample) = read(|cmd| {
                let raw = String::from_utf8(fake(cmd)?).expect("utf8");
                let key = field.split_once(':').expect("field").0;
                let original = raw
                    .split(',')
                    .find(|s| s.contains(key))
                    .expect("key")
                    .trim_matches(['{', '}']);
                Ok(raw.replace(original, field).into_bytes())
            });
            assert!(matches!(pages,Err(e) if e.contains(reason)));
            assert_eq!(sample.commands[0].far_ms, Some(42));
        }
    }
    pub(crate) fn fake(cmd: &[&str]) -> Result<Vec<u8>, String> {
        let body = match cmd {
            ["docket", "stalled", "--json"] => "eyJ0aWNrZXRzIjpbXSwic2tpcHBlZCI6W119",
            ["docket", "question", "ls", "--json"] => "W10=",
            [
                "gh",
                "pr",
                "list",
                "--state",
                "open",
                "--limit",
                "1000",
                "--json",
                "number,title,url,isDraft,baseRefName,headRefName,body",
            ] => {
                "W3sibnVtYmVyIjoxLCJ0aXRsZSI6IkZpeCIsInVybCI6ImxpbmsiLCJpc0RyYWZ0IjpmYWxzZSwiYmFzZVJlZk5hbWUiOiJtYWluIiwiaGVhZFJlZk5hbWUiOiJkZXYiLCJib2R5IjoiVHJ5IGl0In1d"
            }
            _ => panic!("not a permitted read"),
        };
        Ok(
            format!(
                r#"{{"code":0,"ms":42,"timed_out":false,"truncated":false,"stdout":"{body}"}}"#
            )
            .into_bytes(),
        )
    }
    #[test]
    fn populated_queues_show_progress_and_decision_context() {
        let go = br#"{"tickets":[{"id":"app-1","title":"Build","accounted":{"kind":"held","reason":"Review scope"}}],"skipped":[]}"#;
        let questions = br#"[{"id":"q-1","ticket":"app-1","title":"Scope?","kind":"confirm","options":[],"recommendation":"yes","status":"open","created":"today","ask":"Include export?","evidence":["plan.md"],"history":[]}]"#;
        let work = parse(Ok(go.to_vec()), go_cards, "Go").expect("progress");
        assert_eq!(work[0].detail, "Held · Review scope");
        let waiting = parse(Ok(questions.to_vec()), question_cards, "Questions").expect("waiting");
        assert!(
            waiting[0]
                .detail
                .contains("Include export?\nRecommended: yes\nplan.md")
        );
    }

    #[test]
    fn reads_only_three_permitted_commands() {
        let (pages, sample) = read(fake);
        let pages = pages.expect("valid snapshot");
        assert!(pages[2][0].detail.contains("Try it"));
        assert_eq!(sample.commands.map(|c| c.far_ms), [Some(42); 3]);
    }
}
