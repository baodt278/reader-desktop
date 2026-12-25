//! Shared by the formats without a clear chapter structure (TXT, RTF, FB2):
//! collects text into spans, recognizes chapter headings, splits blocks into chapters.

use crate::model::{Block, Chapter, Span};
use crate::{lang::tr, trf};

/// Marks a line break inside a block (like `<br>` in EPUB).
pub const LINE: char = '\u{2028}';

/// Adds text to the spans, into the last one when the style is the same.
pub fn push(spans: &mut Vec<Span>, t: &str, b: bool, i: bool) {
    if t.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut() {
        if last.b == b && last.i == i {
            last.t.push_str(t);
            return;
        }
    }
    spans.push(Span {
        t: t.to_string(),
        b,
        i,
    });
}

/// Collapses white space, turns LINE into '\n', trims both ends.
pub fn clean(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut prev_space = true;
    for sp in spans {
        let mut t = String::with_capacity(sp.t.len());
        for ch in sp.t.chars() {
            match ch {
                LINE | '\n' => {
                    while t.ends_with(' ') {
                        t.pop();
                    }
                    if !(t.is_empty() && out.is_empty()) && !t.ends_with('\n') {
                        t.push('\n');
                    }
                    prev_space = true;
                }
                c if c.is_whitespace() || c == '\u{feff}' => {
                    if !prev_space {
                        t.push(' ');
                        prev_space = true;
                    }
                }
                c => {
                    t.push(c);
                    prev_space = false;
                }
            }
        }
        if !t.is_empty() {
            out.push(Span {
                t,
                b: sp.b,
                i: sp.i,
            });
        }
    }
    while let Some(last) = out.last_mut() {
        let trimmed = last.t.trim_end().to_string();
        if trimmed.is_empty() {
            out.pop();
        } else {
            last.t = trimmed;
            break;
        }
    }
    if let Some(first) = out.first_mut() {
        first.t = first.t.trim_start().to_string();
    }
    out.retain(|s| !s.t.is_empty());
    out
}

/// Makes a block out of spans; None when it would be empty.
pub fn block(k: &str, l: Option<u8>, spans: Vec<Span>) -> Option<Block> {
    let mut s = clean(spans);
    if s.is_empty() {
        return None;
    }
    if k == "h" {
        for sp in &mut s {
            sp.b = false;
        }
    }
    Some(Block {
        k: k.to_string(),
        l,
        s,
    })
}

pub fn text_block(k: &str, l: Option<u8>, text: &str) -> Option<Block> {
    block(
        k,
        l,
        vec![Span {
            t: text.to_string(),
            b: false,
            i: false,
        }],
    )
}

pub fn block_text(b: &Block) -> String {
    b.s.iter()
        .map(|s| s.t.as_str())
        .collect::<String>()
        .trim()
        .to_string()
}

fn title_of(b: &Block) -> String {
    block_text(b)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const SOLO: &[&str] = &[
    "lời mở đầu",
    "lời nói đầu",
    "lời tựa",
    "lời giới thiệu",
    "mở đầu",
    "tiết tử",
    "vĩ thanh",
    "lời kết",
    "phần kết",
    "đoạn kết",
    "phụ lục",
    "lời bạt",
    "lời cảm ơn",
    "lời tác giả",
    "prologue",
    "epilogue",
    "preface",
    "foreword",
    "introduction",
    "afterword",
    "acknowledgments",
];

const KEYWORDS: &[(&str, u8)] = &[
    ("quyển", 1),
    ("tập", 1),
    ("phần", 1),
    ("part", 1),
    ("book", 1),
    ("volume", 1),
    ("chương", 2),
    ("chuong", 2),
    ("hồi", 2),
    ("chapter", 2),
];

const NUMBER_WORDS: &[&str] = &[
    "một", "hai", "ba", "bốn", "tư", "năm", "sáu", "bảy", "bẩy", "tám", "chín", "mười", "mươi",
    "thứ", "nhất", "cuối", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    "ten", "eleven", "twelve", "first", "last",
];

/// Recognizes heading lines such as "Chương 12: ...", "Quyển II", "Lời mở đầu".
/// Gives the level of the heading (1 = volume/part, 2 = chapter).
pub fn heading_level(line: &str) -> Option<u8> {
    let t = line.trim();
    let n = t.chars().count();
    if n == 0 || n > 100 {
        return None;
    }
    let low = t.to_lowercase();
    let bare = low.trim_end_matches(|c: char| c.is_ascii_punctuation() || c.is_whitespace());
    if SOLO.contains(&bare) {
        return Some(2);
    }
    if low.ends_with(',') || low.ends_with(';') || (n > 60 && low.ends_with('.')) {
        return None;
    }
    let mut words = low.split_whitespace();
    let first = words.next()?;
    let (kw, level) = KEYWORDS.iter().find(|(k, _)| first.starts_with(k))?;
    // "Chương1" or "Chương 1"
    let rest = &first[kw.len()..];
    let token = if rest.is_empty() { words.next()? } else { rest };
    let token = token.trim_matches(|c: char| c.is_ascii_punctuation());
    let is_num = token.chars().next().is_some_and(|c| c.is_ascii_digit());
    let is_roman =
        !token.is_empty() && token.len() <= 7 && token.chars().all(|c| "ivxlcdm".contains(c));
    if is_num || is_roman || (rest.is_empty() && NUMBER_WORDS.contains(&token)) {
        Some(*level)
    } else {
        None
    }
}

fn chars_of(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|b| b.s.iter().map(|s| s.t.len()).sum::<usize>())
        .sum()
}

/// Splits the blocks into chapters at the headings; without headings, by length.
pub fn split_chapters(blocks: Vec<Block>, book_title: &str) -> Vec<Chapter> {
    let total = chars_of(&blocks).max(1);
    let mut counts = [0usize; 7];
    for b in &blocks {
        if b.k == "h" {
            counts[b.l.unwrap_or(2).min(6) as usize] += 1;
        }
    }
    // the smallest level with at least 2 headings whose chapters are not too long on average
    let level = (1..=6)
        .find(|&l| counts[l] >= 2 && total / counts[l] <= 60_000)
        .or_else(|| {
            (1..=6)
                .filter(|&l| counts[l] >= 2)
                .max_by_key(|&l| counts[l])
        });

    let Some(level) = level else {
        return chunk(blocks, book_title);
    };

    let mut chapters: Vec<Chapter> = Vec::new();
    let mut cur = Chapter {
        title: String::new(),
        blocks: Vec::new(),
    };
    for b in blocks {
        if b.k == "h" && (b.l.unwrap_or(2) as usize) <= level {
            let only_heads = cur.blocks.iter().all(|x| x.k == "h");
            if only_heads {
                // "Quyển 1" right before "Chương 1" → one chapter
                cur.title = title_of(&b);
            } else {
                chapters.push(std::mem::replace(
                    &mut cur,
                    Chapter {
                        title: title_of(&b),
                        blocks: Vec::new(),
                    },
                ));
            }
        }
        cur.blocks.push(b);
    }
    if !cur.blocks.is_empty() {
        chapters.push(cur);
    }
    finish(chapters, book_title)
}

/// Cuts a book without headings into parts of about 15k characters.
fn chunk(blocks: Vec<Block>, book_title: &str) -> Vec<Chapter> {
    const SIZE: usize = 15_000;
    let mut chapters = Vec::new();
    let mut cur = Vec::new();
    let mut size = 0;
    for b in blocks {
        size += b.s.iter().map(|s| s.t.len()).sum::<usize>();
        cur.push(b);
        if size >= SIZE {
            chapters.push(Chapter {
                title: String::new(),
                blocks: std::mem::take(&mut cur),
            });
            size = 0;
        }
    }
    if !cur.is_empty() {
        // a very short last part joins the one before it
        match chapters.last_mut() {
            Some(prev) if size < SIZE / 4 => prev.blocks.extend(cur),
            _ => chapters.push(Chapter {
                title: String::new(),
                blocks: cur,
            }),
        }
    }
    if chapters.len() == 1 {
        chapters[0].title = book_title.to_string();
    }
    finish(chapters, book_title)
}

pub fn finish(mut chapters: Vec<Chapter>, book_title: &str) -> Vec<Chapter> {
    chapters.retain(|c| !c.blocks.is_empty());
    let single = chapters.len() == 1;
    for (n, c) in (1..).zip(chapters.iter_mut()) {
        if c.title.trim().is_empty() {
            c.title = if single {
                book_title.to_string()
            } else {
                trf!("Part {n}", "Phần {n}")
            };
        }
    }
    chapters
}

/// The file name without its ending (also drops the ".fb2" of ".fb2.zip").
pub fn file_stem(path: &str) -> String {
    let name = std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let low = name.to_lowercase();
    let cut = [
        ".fb2.zip", ".epub", ".fb2", ".fbz", ".mobi", ".prc", ".azw", ".txt", ".rtf",
    ]
    .iter()
    .find(|e| low.ends_with(*e))
    .map(|e| name.len() - e.len())
    .unwrap_or(name.len());
    let s = name[..cut].trim().to_string();
    if s.is_empty() {
        tr("Untitled", "Không tên").into()
    } else {
        s
    }
}

/// Turns bytes into text: BOM → valid UTF-8 → a guess at the encoding.
pub fn decode_guess(bytes: &[u8]) -> String {
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        return enc
            .decode_without_bom_handling(&bytes[bom..])
            .0
            .into_owned();
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    // UTF-16 without a BOM: many zero bytes at even or odd places
    let sample = &bytes[..bytes.len().min(4096)];
    let zeros_odd = sample
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|&&b| b == 0)
        .count();
    let zeros_even = sample.iter().step_by(2).filter(|&&b| b == 0).count();
    let half = sample.len() / 2;
    if half > 16 && zeros_odd > half * 3 / 10 && zeros_even < half / 20 {
        return encoding_rs::UTF_16LE
            .decode_without_bom_handling(bytes)
            .0
            .into_owned();
    }
    if half > 16 && zeros_even > half * 3 / 10 && zeros_odd < half / 20 {
        return encoding_rs::UTF_16BE
            .decode_without_bom_handling(bytes)
            .0
            .into_owned();
    }
    let mut det = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    det.feed(bytes, true);
    let enc = det.guess(Some(b"vn"), chardetng::Utf8Detection::Allow);
    nfc(&enc.decode_without_bom_handling(bytes).0)
}

/// Windows-1258 keeps tone marks as combining characters; join them so that text compares and shows well.
pub fn nfc(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    if s.chars().any(|c| ('\u{300}'..='\u{36f}').contains(&c)) {
        s.nfc().collect()
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_headings() {
        assert_eq!(heading_level("Chương 1: Mở màn"), Some(2));
        assert_eq!(heading_level("CHƯƠNG XII"), Some(2));
        assert_eq!(heading_level("Chương thứ nhất"), Some(2));
        assert_eq!(heading_level("Quyển 2 - Hoàng Bì Tử Phần"), Some(1));
        assert_eq!(heading_level("Chapter 3"), Some(2));
        assert_eq!(heading_level("Lời mở đầu"), Some(2));
        assert_eq!(heading_level("Phần lớn mọi người đều nghĩ vậy."), None);
        assert_eq!(heading_level("Tập trung vào công việc"), None);
        assert_eq!(heading_level("Chương trình hôm nay"), None);
    }

    #[test]
    fn splits_chapters() {
        let mut blocks = Vec::new();
        for c in 1..=3 {
            blocks.push(text_block("h", Some(2), &format!("Chương {c}")).unwrap());
            blocks.push(text_block("p", None, "Nội dung").unwrap());
        }
        let ch = split_chapters(blocks, "Sách");
        assert_eq!(ch.len(), 3);
        assert_eq!(ch[2].title, "Chương 3");
    }
}
