//! Đọc file văn bản thuần (.txt): đoán bảng mã, ghép dòng thành đoạn, tách chương.

use crate::i18n::t as tr;
use crate::model::{Block, Book};
use crate::textbook::{self, heading_level, text_block};

pub fn parse(path: &str) -> Result<Book, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("{}: {e}", tr("Không mở được file", "Cannot open file")))?;
    let text = textbook::decode_guess(&bytes);
    let title = textbook::file_stem(path);
    let blocks = paragraphs(&text);
    if blocks.is_empty() {
        return Err(tr("File trống", "The file is empty"));
    }
    Ok(Book {
        id: String::new(),
        title: title.clone(),
        author: String::new(),
        format: "txt".into(),
        path: path.to_string(),
        chapters: textbook::split_chapters(blocks, &title),
    })
}

/// Độ dài (ký tự) mà các dòng bị ngắt cứng hay chạm tới, nếu file có kiểu ngắt dòng cố định.
fn wrap_width(lines: &[&str]) -> Option<usize> {
    let mut lens: Vec<usize> = lines
        .iter()
        .map(|l| l.trim_end().chars().count())
        .filter(|&n| n > 0)
        .collect();
    if lens.len() < 20 {
        return None;
    }
    lens.sort_unstable();
    let p90 = lens[lens.len() * 9 / 10];
    if !(40..=120).contains(&p90) {
        return None;
    }
    let near = lens
        .iter()
        .filter(|&&n| n * 100 >= p90 * 75 && n <= p90 + 5)
        .count();
    (near * 2 >= lens.len()).then_some(p90)
}

fn ends_sentence(s: &str) -> bool {
    s.trim_end()
        .chars()
        .last()
        .is_some_and(|c| ".!?:…\"”»)".contains(c))
}

pub(crate) fn paragraphs(text: &str) -> Vec<Block> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let wrap = wrap_width(&lines);
    let mut out: Vec<Block> = Vec::new();
    let mut buf = String::new();

    let flush = |buf: &mut String, out: &mut Vec<Block>| {
        let t = buf.trim();
        if !t.is_empty() {
            let b = match heading_level(t) {
                Some(l) => text_block("h", Some(l), t),
                None => text_block("p", None, t),
            };
            out.extend(b);
        }
        buf.clear();
    };

    for line in lines {
        let l = line.trim_end();
        if l.trim().is_empty() {
            flush(&mut buf, &mut out);
            continue;
        }
        match wrap {
            None => {
                // mỗi dòng là một đoạn
                buf.push_str(l);
                flush(&mut buf, &mut out);
            }
            Some(w) => {
                if heading_level(l).is_some() {
                    flush(&mut buf, &mut out);
                    buf.push_str(l);
                    flush(&mut buf, &mut out);
                    continue;
                }
                // dòng mới thụt đầu dòng → đoạn mới
                if line.starts_with([' ', '\t', '\u{3000}']) && !buf.is_empty() {
                    flush(&mut buf, &mut out);
                }
                if !buf.is_empty() {
                    buf.push(' ');
                }
                buf.push_str(l.trim());
                // dòng ngắn kết thúc câu → hết đoạn
                if l.chars().count() * 100 < w * 70 && ends_sentence(l) {
                    flush(&mut buf, &mut out);
                }
            }
        }
    }
    flush(&mut buf, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textbook::block_text;

    #[test]
    fn line_per_paragraph() {
        let b = paragraphs("Chương 1\nMột.\nHai.\n\nChương 2\nBa.");
        assert_eq!(b.len(), 5);
        assert_eq!(b[0].k, "h");
        assert_eq!(block_text(&b[2]), "Hai.");
    }

    #[test]
    fn hard_wrapped() {
        let long = "x".repeat(70);
        let mut s = String::new();
        for _ in 0..30 {
            s += &format!("{long}\n{long}\nkết thúc.\n\n");
        }
        let b = paragraphs(&s);
        assert_eq!(b.len(), 30);
    }
}
