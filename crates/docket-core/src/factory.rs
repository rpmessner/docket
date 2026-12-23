//! Read-only projection of the factory blueprint for the flow map.
use std::{fs, io, path::Path};
use yaml_rust2::{Yaml, YamlLoader};

#[derive(Debug)]
pub struct Blueprint {
    pub start: String,
    pub stages: Vec<Stage>,
}

#[derive(Debug)]
pub struct Stage {
    pub key: String,
    pub next: Vec<String>,
    pub gates: Vec<Gate>,
}

#[derive(Clone, Copy, Debug)]
pub enum Gate {
    Go,
    DesignPick,
    ApprovePr,
}

impl Blueprint {
    /// Reads the blueprint from a local skills checkout. Runner and merge policy are not used.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or its stage graph is malformed.
    pub fn read(path: &Path) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        let docs = YamlLoader::load_from_str(&text)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let blueprint = match docs.as_slice() {
            [doc] => Self::parse(doc),
            _ => None,
        };
        blueprint
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid factory blueprint"))
    }

    fn parse(doc: &Yaml) -> Option<Self> {
        let blueprint = &doc["blueprint"];
        let start = blueprint["start"]["to"].as_str()?.to_owned();
        let stages = blueprint["stages"]
            .as_hash()?
            .iter()
            .map(|(key, stage)| Stage::parse(key.as_str()?, stage))
            .collect::<Option<Vec<_>>>()?;
        let known = |key: &str| stages.iter().any(|s| s.key == key);
        (known(&start)
            && stages
                .iter()
                .all(|stage| stage.next.iter().all(|key| key == "end" || known(key))))
        .then_some(Self { start, stages })
    }
}

impl Stage {
    fn parse(key: &str, stage: &Yaml) -> Option<Self> {
        if key.is_empty() || matches!(key, "start" | "end") {
            return None;
        }
        let to = &stage["to"];
        let next = if let Some(target) = to.as_str() {
            vec![target.to_owned()]
        } else {
            to.as_vec()?
                .iter()
                .map(|route| route["stage"].as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()?
        };
        let gates = stage["gates"]
            .as_hash()
            .into_iter()
            .flat_map(|gates| gates.values())
            .filter_map(|gate| match gate["x-approval"].as_str()? {
                "go" => Some(Gate::Go),
                "design" => Some(Gate::DesignPick),
                "pull-approve" => Some(Gate::ApprovePr),
                _ => None,
            })
            .collect();
        Some(Self {
            key: key.to_owned(),
            next,
            gates,
        })
    }
}
