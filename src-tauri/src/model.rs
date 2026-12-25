use serde::{Deserialize, Serialize};

fn is_false(b: &bool) -> bool {
    !*b
}

/// A run of text in one style (bold / italic).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Span {
    pub t: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub b: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub i: bool,
}

/// A block of content: h (heading), p (paragraph), li (list item), q (quote), pre (code).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Block {
    pub k: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub l: Option<u8>,
    pub s: Vec<Span>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Chapter {
    pub title: String,
    pub blocks: Vec<Block>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Book {
    #[serde(default)]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    pub format: String,
    pub path: String,
    pub chapters: Vec<Chapter>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LibEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    pub format: String,
    pub path: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub added: u64,
    #[serde(default)]
    pub opened: u64,
    /// How far the reader got. The page decides what is in it.
    #[serde(default)]
    pub progress: serde_json::Value,
}
