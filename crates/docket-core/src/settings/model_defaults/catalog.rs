use super::{AUTOMATIC, Kind, OPUS, SOL, SONNET};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
    time::Duration,
};

const HAIKU: &str = "claude:claude-haiku-5-5";
const CLAUDE: [&str; 3] = [OPUS, SONNET, HAIKU];
const BUILD_FALLBACK: [&str; 6] = [
    SOL,
    "anthropic/claude-haiku-5-5",
    "anthropic/claude-sonnet-5-5",
    "anthropic/claude-opus-5-5",
    HAIKU,
    SONNET,
];

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub harness: String,
    pub label: String,
}

impl Model {
    #[must_use]
    pub fn named(id: &str) -> Self {
        let (harness, slug) = match id.split_once(':') {
            Some(("claude", model)) => ("Claude Code", model),
            Some(("agy", model)) => ("Antigravity", model),
            Some(("codex", model)) => ("Codex CLI", model),
            Some(_) | None => match id.split_once('/') {
                Some((_, model)) => ("Pi", model),
                None => ("", id),
            },
        };
        let name = match slug {
            "automatic" => "Automatic",
            "gpt-6.2-sol" => "GPT-6.2 Sol",
            "gpt-6.3-astra" => "GPT-6.3 Astra",
            "gpt-6-luna" => "GPT-6 Luna",
            "claude-opus-5-5" => "Claude Opus 5.5",
            "claude-sonnet-5-5" => "Claude Sonnet 5.5",
            "claude-haiku-5-5" => "Claude Haiku 5.5",
            "gemini-4-neon" => "Gemini 4 Neon",
            _ => slug,
        };
        let label = match id.split_once('/') {
            Some(("openai-codex", _)) => "Pi · ChatGPT".into(),
            Some(("google-ai-ultra", _)) => "Pi · Google AI Ultra".into(),
            Some(("anthropic", _)) => "Pi · Anthropic".into(),
            Some((provider, _)) => format!("Pi · {provider}"),
            None if id == AUTOMATIC => "Owner: Opus 5.5 · Issue: Sonnet 5.5".into(),
            None => harness.into(),
        };
        Self {
            id: id.into(),
            name: name.into(),
            harness: harness.into(),
            label,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Available,
    Limited,
    Missing,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Resolution {
    pub status: Status,
    pub model: Option<Model>,
}

#[derive(Clone, Debug)]
pub struct Catalog {
    listed: BTreeSet<String>,
    limited: BTreeSet<String>,
    build_fallback: Vec<String>,
    agy_chats: BTreeSet<String>,
    agy_coordinators: BTreeSet<String>,
}

fn segment(value: &str, extras: &[u8]) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || extras.contains(&c))
}

pub(super) fn valid_choice(kind: Kind, id: &str) -> bool {
    if id == AUTOMATIC {
        return kind == Kind::Chats;
    }
    if let Some((provider, model)) = id.split_once('/') {
        return kind == Kind::Builds && segment(provider, b"_.-") && segment(model, b"_./:+-");
    }
    id.split_once(':').is_some_and(|(harness, model)| {
        segment(model, b"_.-")
            && match kind {
                Kind::Builds => matches!(harness, "agy" | "claude" | "codex"),
                Kind::Coordinators | Kind::Chats => matches!(harness, "claude" | "agy"),
            }
    })
}

impl Catalog {
    #[must_use]
    pub fn new(
        listed: BTreeSet<String>,
        limited: BTreeSet<String>,
        build_fallback: Vec<String>,
    ) -> Self {
        let agy_chats: BTreeSet<String> = listed
            .iter()
            .filter(|id| id.starts_with("agy:"))
            .cloned()
            .collect();
        Self {
            listed,
            limited,
            build_fallback,
            agy_coordinators: agy_chats.clone(),
            agy_chats,
        }
    }

    /// Identify installed models and read the existing dispatch usage marks. No sessions start here.
    #[must_use]
    pub fn discover() -> Self {
        let home = docket_platform::expand_home("~".into());
        let mut listed = BTreeSet::new();
        if let Some(rows) = probe(&home, "pi", &["--list-models"]) {
            listed.extend(rows.lines().filter_map(|line| {
                let mut words = line.split_whitespace();
                let (provider, model) = (words.next()?, words.next()?);
                (provider != "No" && (provider, model) != ("provider", "model"))
                    .then(|| format!("{provider}/{model}"))
            }));
        }
        if docket_platform::checkout::installed_command("claude").is_some() {
            listed.extend(CLAUDE.map(str::to_owned));
        }
        let guard = if let Ok(dispatch) = home.join(".agents/skills/dispatch").canonicalize() {
            dispatch
                .ancestors()
                .nth(2)
                .map(|root| root.join("pi/house-guard"))
        } else {
            None
        };
        let build_agy = guard
            .as_ref()
            .is_some_and(|dir| dir.join("agy-hook.py").is_file());
        let chat_agy = crate::herdr::owner_chat::guard_available(&home);
        let coordinator_agy = crate::herdr::agy_coordinator::guard_ready(&home).is_ok();
        let agy_rows = (build_agy || chat_agy || coordinator_agy)
            .then(|| probe(&home, "agy", &["models"]))
            .flatten()
            .unwrap_or_default();
        if build_agy {
            listed.extend(agy_rows.lines().filter_map(|line| {
                let id = line.rsplit('\r').next()?.split_whitespace().next()?;
                Some(format!("agy:{id}"))
            }));
        }
        let agy_models: BTreeSet<String> = agy_rows
            .lines()
            .filter_map(|line| {
                let (id, _) = line.rsplit('\r').next()?.split_once('\t')?;
                let id = format!("agy:{}", id.trim());
                valid_choice(Kind::Chats, &id).then_some(id)
            })
            .collect();
        if guard
            .as_ref()
            .is_some_and(|dir| dir.join("codex-hook.py").is_file())
            && let Some(text) = probe(&home, "codex", &["debug", "models"])
            && let Ok(catalog) = serde_json::from_str::<CodexCatalog>(&text)
        {
            listed.extend(
                catalog
                    .models
                    .into_iter()
                    .filter(|row| row.visibility == "list")
                    .map(|row| format!("codex:{}", row.slug)),
            );
        }
        let limited = dispatch_limits();
        listed.retain(|id| valid_choice(Kind::Builds, id));
        let mut catalog = Self::new(listed, limited, BUILD_FALLBACK.map(str::to_owned).to_vec());
        catalog.agy_coordinators = if coordinator_agy {
            agy_models.clone()
        } else {
            BTreeSet::new()
        };
        catalog.agy_chats = if chat_agy {
            agy_models
        } else {
            BTreeSet::new()
        };
        catalog
    }

    #[must_use]
    pub fn options(&self, kind: Kind) -> Vec<Model> {
        let candidates = match kind {
            Kind::Chats => self.listed.union(&self.agy_chats).collect::<Vec<_>>(),
            Kind::Coordinators => self.listed.union(&self.agy_coordinators).collect(),
            Kind::Builds => self.listed.iter().collect(),
        };
        let mut models: Vec<_> = candidates
            .into_iter()
            .filter(|id| self.allows(kind, id))
            .map(|id| Model::named(id))
            .collect();
        models.sort_by_cached_key(|model| {
            (
                kind == Kind::Coordinators && model.harness != "Claude Code",
                model.name.to_lowercase(),
                model.label.clone(),
            )
        });
        if kind == Kind::Chats {
            models.insert(0, Model::named(AUTOMATIC));
        }
        models
    }

    #[must_use]
    pub fn allows(&self, kind: Kind, id: &str) -> bool {
        valid_choice(kind, id)
            && match (kind, id.starts_with("agy:")) {
                (Kind::Chats, true) => self.agy_chats.contains(id),
                (Kind::Coordinators, true) => self.agy_coordinators.contains(id),
                _ => id == AUTOMATIC || self.listed.contains(id),
            }
    }

    /// Resolve a saved choice for a new session, not for a running session or a one-off pin.
    /// `issue_chat` distinguishes the two chat defaults when the saved choice is Automatic.
    #[must_use]
    pub fn resolve(&self, kind: Kind, saved: &str, issue_chat: bool) -> Resolution {
        let preferred = if kind == Kind::Chats && saved == AUTOMATIC {
            if issue_chat { SONNET } else { OPUS }
        } else {
            saved
        };
        let status = if (issue_chat && kind == Kind::Chats && preferred.starts_with("agy:"))
            || !self.allows(kind, preferred)
        {
            Status::Missing
        } else if self.limited.contains(preferred) {
            Status::Limited
        } else {
            Status::Available
        };
        let usable =
            |id: &str| id != preferred && self.allows(kind, id) && !self.limited.contains(id);
        let next = match (status, kind) {
            (Status::Available, _) => Some(preferred),
            (Status::Missing, Kind::Builds) if usable(SOL) => Some(SOL),
            (Status::Limited | Status::Missing, Kind::Builds) => {
                let order = &self.build_fallback;
                let start = order
                    .iter()
                    .position(|id| id == preferred)
                    .map_or(0, |index| index.saturating_add(1));
                order
                    .iter()
                    .cycle()
                    .skip(start)
                    .take(order.len())
                    .map(String::as_str)
                    .find(|id| usable(id))
            }
            (Status::Limited | Status::Missing, Kind::Coordinators)
                if preferred.starts_with("agy:") =>
            {
                None
            }
            (Status::Limited | Status::Missing, Kind::Coordinators | Kind::Chats) => {
                let order = if issue_chat {
                    [SONNET, OPUS]
                } else {
                    [OPUS, SONNET]
                };
                order.into_iter().find(|id| usable(id))
            }
        };
        Resolution {
            status,
            model: next.map(Model::named),
        }
    }
}

#[derive(Deserialize)]
struct CodexCatalog {
    models: Vec<CodexModel>,
}
#[derive(Deserialize)]
struct CodexModel {
    slug: String,
    visibility: String,
}
#[derive(Deserialize)]
struct Mark {
    until: Option<jiff::Timestamp>,
}

fn dispatch_limits() -> BTreeSet<String> {
    let Some(dir) = docket_platform::state_home() else {
        return BTreeSet::new();
    };
    let path = dir.join("dispatch/limited.json");
    let now = jiff::Timestamp::now();
    if let Ok(bytes) = fs::read(path)
        && let Ok(marks) = serde_json::from_slice::<BTreeMap<String, Mark>>(&bytes)
    {
        return marks
            .into_iter()
            .filter(|(_, mark)| mark.until.is_none_or(|until| until > now))
            .map(|(id, _)| id)
            .collect();
    }
    BTreeSet::new()
}

fn probe(home: &Path, name: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new(docket_platform::checkout::installed_command(name)?);
    command.args(args);
    let Ok(output) =
        docket_platform::checkout::run(home, None, Duration::from_secs(6), 2_097_152, command)
    else {
        return None;
    };
    if output.status.success()
        && let Ok(text) = String::from_utf8(output.stdout)
    {
        Some(text)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{BUILD_FALLBACK, Catalog, Kind};

    #[test]
    fn a_limited_unranked_build_falls_back_to_pi_before_claude() {
        let saved = "codex:gpt-6.2-sol";
        let pi = "openai-codex/gpt-6.2-sol";
        let catalog = Catalog::new(
            [
                saved,
                pi,
                "anthropic/claude-haiku-5-5",
                "claude:claude-haiku-5-5",
            ]
            .map(str::to_owned)
            .into(),
            [saved.to_owned()].into(),
            BUILD_FALLBACK.map(str::to_owned).to_vec(),
        );
        let next = catalog.resolve(Kind::Builds, saved, false);
        assert_eq!(next.model.unwrap().id, pi);
    }
}
