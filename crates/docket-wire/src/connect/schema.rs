//! The small subset of JSON Schema needed by the connection. Typed message
//! declarations drive the properties, tags, required fields and references.
use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Default, Serialize)]
pub(super) struct Node {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    dialect: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'static str>,
    #[serde(rename = "$ref", skip_serializing_if = "Option::is_none")]
    reference: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    types: Option<Types>,
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<&'static str>,
    #[serde(rename = "const", skip_serializing_if = "Option::is_none")]
    constant: Option<Constant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    minimum: Option<u32>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    properties: BTreeMap<&'static str, Node>,
    #[serde(rename = "oneOf", skip_serializing_if = "Vec::is_empty")]
    alternatives: Vec<Node>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    required: Vec<&'static str>,
    #[serde(rename = "enum", skip_serializing_if = "Vec::is_empty")]
    values: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    items: Option<Box<Node>>,
    #[serde(
        rename = "additionalProperties",
        skip_serializing_if = "Option::is_none"
    )]
    additional: Option<Box<Node>>,
    #[serde(rename = "$defs", skip_serializing_if = "BTreeMap::is_empty")]
    definitions: BTreeMap<&'static str, Node>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Types {
    One(&'static str),
    Either([&'static str; 2]),
}

#[derive(Serialize)]
#[serde(untagged)]
enum Constant {
    Text(&'static str),
    Number(u32),
}

pub(super) trait Describe {
    const OPTIONAL: bool = false;
    fn field() -> Node;
}

macro_rules! text {
    ($($ty:ty),+) => {$(
        impl Describe for $ty {
            fn field() -> Node { Node::typed("string") }
        }
    )+};
}
text!(String, PathBuf);

impl Describe for bool {
    fn field() -> Node {
        Node::typed("boolean")
    }
}

impl Describe for u32 {
    fn field() -> Node {
        Node {
            format: Some("uint32"),
            minimum: Some(0),
            ..Node::typed("integer")
        }
    }
}

impl Describe for Option<String> {
    const OPTIONAL: bool = true;
    fn field() -> Node {
        Node {
            types: Some(Types::Either(["string", "null"])),
            ..Node::default()
        }
    }
}

impl Describe for Option<u32> {
    const OPTIONAL: bool = true;
    fn field() -> Node {
        Node {
            types: Some(Types::Either(["integer", "null"])),
            ..u32::field()
        }
    }
}

impl<T: Describe> Describe for Vec<T> {
    fn field() -> Node {
        Node {
            items: Some(Box::new(T::field())),
            ..Node::typed("array")
        }
    }
}

impl<T: Describe> Describe for BTreeMap<String, T> {
    fn field() -> Node {
        Node {
            additional: Some(Box::new(T::field())),
            ..Node::typed("object")
        }
    }
}

impl Node {
    fn typed(word: &'static str) -> Self {
        Self {
            types: Some(Types::One(word)),
            ..Self::default()
        }
    }

    pub(super) fn object() -> Self {
        Self::typed("object")
    }

    pub(super) fn reference(name: &str) -> Self {
        Self {
            reference: Some(format!("#/$defs/{name}")),
            ..Self::default()
        }
    }

    pub(super) fn words(values: Vec<&'static str>) -> Self {
        Self {
            values,
            ..Self::typed("string")
        }
    }

    pub(super) fn choices(alternatives: Vec<Self>) -> Self {
        Self {
            alternatives,
            ..Self::default()
        }
    }

    pub(super) const fn described(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }

    pub(super) fn variants(&mut self, variants: Vec<Self>) {
        self.alternatives = variants;
    }

    pub(super) fn tag(&mut self, key: &'static str, value: &'static str) {
        let tag = Self {
            constant: Some(Constant::Text(value)),
            ..Self::typed("string")
        };
        self.property(key, tag, true);
    }

    pub(super) fn property(&mut self, name: &'static str, field: Self, required: bool) {
        self.properties.insert(name, field);
        if required {
            self.required.push(name);
        }
    }

    pub(super) fn field<T: Describe>(&mut self, name: &'static str) {
        self.property(name, T::field(), !T::OPTIONAL);
    }

    pub(super) fn flatten(&mut self, parent: Self) {
        self.properties.extend(parent.properties);
        self.required.extend(parent.required);
    }

    pub(super) fn contract(version: u32, definitions: BTreeMap<&'static str, Self>) -> Self {
        let mut root = Self {
            title: Some("Docket connection"),
            dialect: Some("https://json-schema.org/draft/2020-12/schema"),
            definitions,
            ..Self::object()
        };
        root.property(
            "version",
            Self {
                constant: Some(Constant::Number(version)),
                ..u32::field()
            },
            true,
        );
        root.property("from_foreman", Self::reference("FromForeman"), true);
        root.property("from_docket", Self::reference("FromDocket"), true);
        root
    }
}
