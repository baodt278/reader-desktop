//! Tiện ích chung cho các định dạng không có cấu trúc chương rõ ràng (TXT, RTF, FB2):
//! gom chữ thành Span, nhận diện tiêu đề chương, tách khối thành chương.

use crate::i18n::t as tr;
use crate::model::{Block, Chapter, Span};

/// Ký tự đánh dấu xuống dòng trong một khối (giống `<br>` của EPUB).
pub const LINE: char = '\u{2028}';

/// Thêm chữ vào danh sách span, gộp với span trước nếu cùng kiểu.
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

/// Gộp khoảng trắng, đổi LINE thành '\n', cắt khoảng trắng hai đầu.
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

/// Tạo khối từ span; trả về None nếu khối rỗng.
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

/// Nhận diện dòng tiêu đề kiểu "Chương 12: ...", "Quyển II", "Lời mở đầu".
/// Trả về cấp tiêu đề (1 = quyển/phần, 2 = chương).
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
    // "Chương1" hoặc "Chương 1"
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

/// Chia danh sách khối thành chương theo tiêu đề; nếu không có tiêu đề thì cắt theo độ dài.
pub fn split_chapters(blocks: Vec<Block>, book_title: &str) -> Vec<Chapter> {
    let total = chars_of(&blocks).max(1);
    let mut counts = [0usize; 7];
    for b in &blocks {
        if b.k == "h" {
            counts[b.l.unwrap_or(2).min(6) as usize] += 1;
        }
    }
    // cấp nhỏ nhất có ≥ 2 tiêu đề mà mỗi chương trung bình không quá dài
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
                // "Quyển 1" ngay trước "Chương 1" → cùng một chương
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

/// Cắt sách không có tiêu đề thành các phần ~15k ký tự.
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
        // phần cuối quá ngắn thì nối vào phần trước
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
    for (i, c) in chapters.iter_mut().enumerate() {
        if c.title.trim().is_empty() {
            c.title = if i == 0 && single {
                book_title.to_string()
            } else {
                format!("{} {}", tr("Phần", "Part"), i + 1)
            };
        }
    }
    chapters
}

/// Tên file không có phần mở rộng (bỏ cả ".fb2" trong ".fb2.zip").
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
        tr("Không tên", "Untitled")
    } else {
        s
    }
}

/// Giải mã byte thành chuỗi: BOM → UTF-8 hợp lệ → đoán bảng mã.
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
    // UTF-16 không có BOM: nhiều byte 0 ở vị trí chẵn/lẻ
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

/// Windows-1258 tách dấu thanh thành ký tự tổ hợp; gộp lại để so khớp và hiển thị chuẩn.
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
