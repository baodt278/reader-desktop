use serde::{Deserialize, Serialize};

fn is_false(b: &bool) -> bool {
    !*b
}

/// Một đoạn chữ cùng kiểu (đậm / nghiêng).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Span {
    pub t: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub b: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub i: bool,
}

/// Một khối nội dung: h (tiêu đề), p (đoạn), li (mục danh sách), q (trích dẫn), pre (mã).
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
    /// Tiến độ đọc, do frontend quản lý.
    #[serde(default)]
    pub progress: serde_json::Value,
}
