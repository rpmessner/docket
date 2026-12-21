use super::{Action, Kind, Question, State};
use crate::Role;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fmt::{self, Write as _},
    io::{self, Error},
};

// Keep presentation order on disk. A serde_json::Value would lose repeated keys.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Named<T>(Vec<(String, T)>);

impl<T: Serialize> Serialize for Named<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(key, value)| (key, value)))
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Named<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> de::Visitor<'de> for Visitor<T> {
            type Value = Named<T>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object with unique names")
            }
            fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut pairs = Vec::new();
                let mut names = BTreeSet::new();
                while let Some((name, value)) = map.next_entry::<String, T>()? {
                    if !names.insert(name.clone()) {
                        return Err(de::Error::custom("duplicate design key"));
                    }
                    pairs.push((name, value));
                }
                Ok(Named(pairs))
            }
        }
        d.deserialize_map(Visitor(std::marker::PhantomData))
    }
}
impl<T> Named<T> {
    fn get(&self, key: &str) -> Option<&T> {
        self.0.iter().find(|(name, _)| name == key).map(|(_, v)| v)
    }
    fn canonicalize(&mut self) {
        self.0
            .sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignOptions(Named<Named<Pictures>>);

// Keep arrays exactly as filed: their serialization binds historical picks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "supply an after URL for each change and an optional shared before URL, or use legacy URL arrays"
)]
enum Pictures {
    Legacy(Vec<String>),
    Named {
        after: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
    },
}

impl Pictures {
    fn filed(&self) -> Vec<&str> {
        match self {
            Self::Legacy(urls) => urls.iter().map(String::as_str).collect(),
            Self::Named { before, after } => {
                before.iter().chain([after]).map(String::as_str).collect()
            }
        }
    }
}

pub(crate) fn segment(name: &str) -> bool {
    !name.is_empty()
        && !matches!(name, "." | "..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
pub(crate) fn pr_assets_image(url: &str, ticket: &str, change: &str) -> bool {
    crate::forge::design_asset(url)
        .and_then(|(_, stem)| stem.strip_prefix(&format!("{ticket}/{change}/")))
        .is_some_and(segment)
}

impl DesignOptions {
    /// Each submitted URL once, without projecting shared pictures into other columns.
    #[must_use]
    pub fn filed(&self, option: &str) -> Option<impl Iterator<Item = (&str, Vec<&str>)>> {
        Some(
            self.0
                .get(option)?
                .0
                .iter()
                .map(|(name, pictures)| (name.as_str(), pictures.filed())),
        )
    }

    #[must_use]
    pub fn named_sides(&self) -> bool {
        self.0.0.iter().any(|(_, changes)| {
            changes
                .0
                .iter()
                .any(|(_, pictures)| matches!(pictures, Pictures::Named { .. }))
        })
    }

    /// Named changes in evidence order. An empty iterator is a non-design
    /// choice (such as Neither); `None` means the option does not exist.
    #[must_use]
    pub fn changes(&self, option: &str) -> Option<impl Iterator<Item = (&str, Vec<&str>)>> {
        let changes = self.0.get(option)?;
        Some(changes.0.iter().map(|(name, pictures)| {
            let urls = match pictures {
                Pictures::Legacy(_) => pictures.filed(),
                Pictures::Named { after, .. } => self
                    .shared_before(name)
                    .into_iter()
                    .chain([after.as_str()])
                    .collect(),
            };
            (name.as_str(), urls)
        }))
    }

    #[must_use]
    pub fn shared_before(&self, change: &str) -> Option<&str> {
        self.0
            .0
            .iter()
            .find_map(|(_, changes)| match changes.get(change)? {
                Pictures::Named { before, .. } => before.as_deref(),
                Pictures::Legacy(_) => None,
            })
    }

    pub(super) fn same_repo(&self, origin: &crate::forge::Repo) -> bool {
        let Self(mapping) = self;
        mapping.0.iter().all(|(_, changes)| {
            changes.0.iter().all(|(_, urls)| {
                urls.filed().into_iter().all(|url| {
                    crate::forge::design_asset(url)
                        .is_some_and(|(slug, _)| slug.eq_ignore_ascii_case(origin.slug()))
                })
            })
        })
    }
    pub(super) fn all_local(&self) -> bool {
        let Self(mapping) = self;
        mapping.0.iter().all(|(_, changes)| {
            changes.0.iter().all(|(_, urls)| {
                urls.filed()
                    .into_iter()
                    .all(crate::evidence::valid_local_path)
            })
        })
    }
    fn images(&self, q: &Question) -> io::Result<usize> {
        let h = &q.header;
        let ticket = h
            .ticket
            .as_deref()
            .ok_or_else(|| Error::other("design requires a ticket"))?;
        let Self(mapping) = self;
        if mapping.0.len() != h.options.len() {
            return Err(Error::other("design options must match options"));
        }
        let mut evidence = q.evidence.iter();
        let mut seen = BTreeSet::new();
        let mut named = None;
        let mut source = None;
        let mut shared = BTreeSet::new();
        for option in &h.options {
            let changes = mapping
                .get(option)
                .ok_or_else(|| Error::other("missing design option"))?;
            if option.trim() != option || option.contains(char::is_control) {
                return Err(Error::other("invalid design option name"));
            }
            for (name, pictures) in &changes.0 {
                let is_named = matches!(pictures, Pictures::Named { .. });
                if named
                    .replace(is_named)
                    .is_some_and(|previous| previous != is_named)
                {
                    return Err(Error::other("use named after pictures throughout a design"));
                }
                if matches!(
                    pictures,
                    Pictures::Named {
                        before: Some(_),
                        ..
                    }
                ) && !shared.insert(name)
                {
                    return Err(Error::other("file before once per change"));
                }
                let urls = pictures.filed();
                if !segment(name)
                    || urls.is_empty()
                    || !q
                        .ask
                        .split(|c: char| !c.is_alphanumeric() && !matches!(c, '-' | '_' | '.'))
                        .any(|word| word.trim_end_matches('.') == name)
                {
                    return Err(Error::other("name each pictured change in the ask"));
                }
                for url in urls {
                    let kind = if pr_assets_image(url, ticket, name) {
                        crate::evidence::Source::PrAssets
                    } else if crate::evidence::valid_local_path(url) {
                        crate::evidence::Source::Local
                    } else {
                        return Err(Error::other(
                            "expected unique immutable design images in evidence order",
                        ));
                    };
                    if source
                        .replace(kind)
                        .is_some_and(|previous| previous != kind)
                        || evidence.next().map(String::as_str) != Some(url)
                        || !seen.insert(url)
                    {
                        return Err(Error::other(
                            "expected unique immutable design images in evidence order",
                        ));
                    }
                }
            }
        }
        if !(1..=crate::evidence::PICTURE_LIMIT).contains(&seen.len()) {
            return Err(Error::other(format!(
                "design requires 1 to {} images",
                crate::evidence::PICTURE_LIMIT
            )));
        }
        Ok(seen.len())
    }
}

// RFC 8785 for this string/array/null shape. Static keys are already sorted;
// the two user-keyed levels sort by UTF-16 code units, not UTF-8 bytes.
#[derive(Serialize)]
struct Proposal<'a> {
    ask: &'a str,
    design_options: DesignOptions,
    evidence: &'a [String],
    id: &'a str,
    options: &'a [String],
    recommendation: Option<&'a str>,
    ticket: Option<&'a str>,
    title: &'a str,
}
impl Question {
    pub(super) fn fingerprint(&self, count: usize) -> io::Result<String> {
        let h = &self.header;
        let DesignOptions(mut mapping) = h
            .design_options
            .clone()
            .ok_or_else(|| Error::other("missing design_options"))?;
        mapping.canonicalize();
        for (_, changes) in &mut mapping.0 {
            changes.canonicalize();
        }
        let bytes = serde_json::to_vec(&Proposal {
            ask: &self.ask,
            design_options: DesignOptions(mapping),
            evidence: self
                .evidence
                .get(..count)
                .ok_or_else(|| Error::other("missing design evidence"))?,
            id: &h.id,
            options: &h.options,
            recommendation: h.recommendation.as_deref(),
            ticket: h.ticket.as_deref(),
            title: &h.title,
        })?;
        let mut result = String::with_capacity(64);
        for byte in Sha256::digest(bytes) {
            write!(result, "{byte:02x}").map_err(Error::other)?;
        }
        Ok(result)
    }
    pub(super) fn validate_design(&self) -> io::Result<()> {
        let h = &self.header;
        if h.kind != Kind::Design {
            if h.design_options.is_some()
                || h.supersedes.is_some()
                || self
                    .history
                    .iter()
                    .any(|e| (e.by.is_some() && h.kind != Kind::Review) || e.proposal.is_some())
            {
                return Err(Error::other("unexpected design metadata"));
            }
            return Ok(());
        }
        let mut count = h
            .design_options
            .as_ref()
            .ok_or_else(|| Error::other("missing design_options"))?
            .images(self)?;
        for entry in &self.history {
            let expected = match &entry.action {
                Action::AddEvidence(items) => {
                    if !items.iter().all(|s| supplemental(s)) {
                        return Err(Error::other("design context must be a non-image reference"));
                    }
                    count = count.saturating_add(items.len());
                    None
                }
                Action::Write(_) | Action::Pick(_) => Some(self.fingerprint(count)?),
                Action::Withdraw
                | Action::RequestEvidence
                | Action::Reopen
                | Action::SetAside
                | Action::Accept
                | Action::Review(_) => None,
            };
            if entry.proposal != expected {
                return Err(Error::other("stale design proposal"));
            }
        }
        if count != self.evidence.len() {
            return Err(Error::other("unexpected design evidence"));
        }
        Ok(())
    }
}

fn supplemental(item: &str) -> bool {
    let lower = item.to_ascii_lowercase();
    !crate::forge::contains_pull_url(item)
        && !crate::forge::mentions_pull(&lower)
        && !lower.contains('%')
        && !lower.contains("raw=true")
        && ![
            ".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".avif", ".bmp", ".ico", ".tiff",
        ]
        .iter()
        .any(|ext| lower.contains(ext))
}

/// Dispatch from a fresh, replayed and chain-validated `Questions::list` snapshot.
/// Only a ticket's own exact label applies. An owner-specified look needs no
/// pick unless one is already pending. List order is not proposal order.
/// # Errors
/// Propagates fingerprint errors instead of falling back to an older pick.
pub fn design_wait(ticket: &crate::Ticket, rows: &[Question]) -> io::Result<Option<&'static str>> {
    use crate::work_approval::{Visual, check};
    if !ticket.labels.iter().any(|label| label == "design") {
        return Ok(None);
    }
    let current = rows.iter().find(|q| {
        q.header.kind == Kind::Design
            && q.header.ticket.as_ref() == Some(&ticket.id)
            && !rows
                .iter()
                .any(|row| row.header.supersedes.as_ref() == Some(&q.header.id))
    });
    Ok(match current.map(|q| (q.header.status, q)) {
        Some((State::Open | State::SetAside, _)) => Some("pending"),
        _ if matches!(check(ticket).visual, Some(Visual::Specified(_))) => None,
        None | Some((State::Absent | State::Withdrawn, _)) => Some("missing"),
        Some((State::NeedsEvidence, _)) => Some("incomplete"),
        Some((State::Answered, q)) if q.verdict(true)?.design_approved => None,
        Some((State::Answered, _)) => Some("not_approved"),
    })
}

#[derive(Debug, Serialize)]
pub struct DesignVerdict {
    pub design_approved: bool,
    pub proposal: String,
    pub approved_option: Option<String>,
}

impl Question {
    // Called only after replay and chain validation under the store lock.
    pub(crate) fn verdict(&self, current: bool) -> io::Result<DesignVerdict> {
        let h = &self.header;
        let proposal = self.fingerprint(self.evidence.len())?;
        let pick = match &h.answer {
            Some(Action::Pick(items)) => match items.as_slice() {
                [one] => Some(one),
                _ => None,
            },
            _ => None,
        };
        let pictured = pick
            .and_then(|key| h.design_options.as_ref()?.0.get(key))
            .is_some_and(|changes| !changes.0.is_empty());
        let bound = self
            .history
            .last()
            .is_some_and(|e| e.by == Some(Role::Owner) && e.proposal.as_ref() == Some(&proposal));
        let refusals = [
            (h.kind != Kind::Design, "not design"),
            (!current, "superseded"),
            (h.status != State::Answered, "unanswered"),
            (pick.is_none(), "not one pick"),
            (!bound, "not a bound owner answer"),
            (!pictured, "no design"),
        ];
        let approved_option = pick
            .filter(|_| !refusals.iter().any(|(reject, _)| *reject))
            .cloned();
        Ok(DesignVerdict {
            design_approved: approved_option.is_some(),
            proposal,
            approved_option,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DesignOptions;

    #[test]
    fn shared_before_follows_the_change_not_the_option() {
        let options: DesignOptions = serde_json::from_str(
            r#"{"A":{"badge":{"before":"old","after":"blue"}},"B":{"badge":{"after":"red"}}}"#,
        )
        .expect("named pictures");
        let (_, urls) = options.changes("B").expect("B").next().expect("badge");
        assert_eq!(urls, ["old", "red"]);
    }

    #[test]
    fn changes_preserve_evidence_order_and_distinguish_empty_from_missing() {
        let options: DesignOptions = serde_json::from_str(
            r#"{"A":{"zoom":["before","after"],"badge":["small"]},"Neither":{}}"#,
        )
        .expect("mapping");
        let mut changes = options.changes("A").expect("pictured");
        let (name, images) = changes.next().expect("first change");
        assert_eq!(name, "zoom");
        assert_eq!(images, ["before", "after"]);
        assert_eq!(changes.next().expect("second change").0, "badge");
        assert_eq!(options.changes("Neither").expect("empty").count(), 0);
        assert!(options.changes("missing").is_none());
    }
}
