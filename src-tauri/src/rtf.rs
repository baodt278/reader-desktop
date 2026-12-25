//! Reads RTF: a minimal parser for paragraphs, bold/italic and headings (outline level).

use crate::model::{Block, Book, Span};
use crate::textbook::{self, heading_level, push};
use crate::{lang::tr, trf};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Dest {
    Text,
    Skip,
    /// skip even the \title/\author inside (the ANSI copy of \upr)
    SkipAll,
    FontTable,
    Title,
    Author,
}

#[derive(Clone, Copy)]
struct State {
    dest: Dest,
    b: bool,
    i: bool,
    uc: usize,
    cp: u16,
}

struct Parser {
    stack: Vec<State>,
    st: State,
    ansi_cp: u16,
    fonts: HashMap<i32, u16>,
    font_no: i32,
    spans: Vec<Span>,
    bytes: Vec<u8>,
    skip_chars: usize,
    outline: Option<u8>,
    blocks: Vec<Block>,
    title: String,
    author: String,
}

/// \fcharset → code page.
fn charset_cp(cs: i32) -> Option<u16> {
    Some(match cs {
        0 => 1252,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    })
}

fn decode_cp(cp: u16, bytes: &[u8]) -> String {
    let label = match cp {
        65001 => "utf-8",
        932 => "shift_jis",
        936 => "gbk",
        949 => "euc-kr",
        950 => "big5",
        874 => "windows-874",
        1250..=1258 => return decode_label(&format!("windows-{cp}"), bytes),
        _ => "windows-1252",
    };
    decode_label(label, bytes)
}

fn decode_label(label: &str, bytes: &[u8]) -> String {
    let enc =
        encoding_rs::Encoding::for_label(label.as_bytes()).unwrap_or(encoding_rs::WINDOWS_1252);
    crate::textbook::nfc(&enc.decode_without_bom_handling(bytes).0)
}

const SKIP_DESTS: &[&str] = &[
    "colortbl",
    "stylesheet",
    "listtable",
    "listoverridetable",
    "rsidtbl",
    "pict",
    "object",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "footnote",
    "xmlnstbl",
    "themedata",
    "colorschememapping",
    "datastore",
    "latentstyles",
    "filetbl",
    "revtbl",
    "nonshppict",
    "shp",
    "fldinst",
    "generator",
    "operator",
    "company",
    "subject",
    "keywords",
    "comment",
    "doccomm",
    "category",
    "manager",
    "hlinkbase",
    "pgdsctbl",
    "mmathPr",
    "info",
];

impl Parser {
    fn text(&mut self, s: &str) {
        match self.st.dest {
            Dest::Text => push(&mut self.spans, s, self.st.b, self.st.i),
            Dest::Title => self.title.push_str(s),
            Dest::Author => self.author.push_str(s),
            _ => {}
        }
    }

    fn flush_bytes(&mut self) {
        if !self.bytes.is_empty() {
            let b = std::mem::take(&mut self.bytes);
            let s = decode_cp(self.st.cp, &b);
            self.text(&s);
        }
    }

    fn par(&mut self) {
        self.flush_bytes();
        let spans = std::mem::take(&mut self.spans);
        let raw: String = spans.iter().map(|s| s.t.as_str()).collect();
        let (k, l) = match self.outline {
            Some(l) => ("h", Some(l + 1)),
            None => match heading_level(&raw) {
                Some(l) => ("h", Some(l)),
                None => ("p", None),
            },
        };
        self.blocks.extend(textbook::block(k, l, spans));
    }

    fn word(&mut self, w: &str, n: Option<i32>) {
        self.flush_bytes();
        let on = n != Some(0);
        if self.st.dest == Dest::FontTable {
            match w {
                "f" => self.font_no = n.unwrap_or(0),
                "fcharset" => {
                    if let Some(cp) = n.and_then(charset_cp) {
                        self.fonts.insert(self.font_no, cp);
                    }
                }
                _ => {}
            }
            return;
        }
        match w {
            "par" | "sect" | "page" | "row" => self.par(),
            "line" => {
                self.flush_bytes();
                self.text("\u{2028}");
            }
            "tab" | "cell" => self.text(" "),
            "b" => {
                self.flush_bytes();
                self.st.b = on;
            }
            "i" => {
                self.flush_bytes();
                self.st.i = on;
            }
            "plain" => {
                self.flush_bytes();
                self.st.b = false;
                self.st.i = false;
            }
            "pard" => self.outline = None,
            "outlinelevel" => self.outline = n.map(|v| v.clamp(0, 5) as u8),
            "uc" => self.st.uc = n.unwrap_or(1).max(0) as usize,
            "u" => {
                self.flush_bytes();
                let mut v = n.unwrap_or(0);
                if v < 0 {
                    v += 65536;
                }
                if let Some(c) = char::from_u32(v as u32) {
                    self.text(&c.to_string());
                }
                self.skip_chars = self.st.uc;
            }
            "ansicpg" => {
                if let Some(v) = n {
                    self.ansi_cp = v as u16;
                    self.st.cp = v as u16;
                }
            }
            "f" => {
                self.flush_bytes();
                self.st.cp = n
                    .and_then(|f| self.fonts.get(&f).copied())
                    .unwrap_or(self.ansi_cp);
            }
            "emdash" => self.text("—"),
            "endash" => self.text("–"),
            "lquote" => self.text("‘"),
            "rquote" => self.text("’"),
            "ldblquote" => self.text("“"),
            "rdblquote" => self.text("”"),
            "bullet" => self.text("•"),
            "fonttbl" => self.st.dest = Dest::FontTable,
            "title" => self.st.dest = Dest::Title,
            "author" => self.st.dest = Dest::Author,
            w if SKIP_DESTS.contains(&w) => self.st.dest = Dest::Skip,
            _ => {}
        }
    }
}

pub fn parse(path: &str) -> Result<Book, String> {
    let data = std::fs::read(path)
        .map_err(|e| trf!("Cannot open file: {e}", "Không mở được file: {e}"))?;
    if !data.starts_with(b"{\\rtf") {
        return Err(tr("Not a valid RTF file", "Không phải file RTF hợp lệ").into());
    }
    let base = State {
        dest: Dest::Text,
        b: false,
        i: false,
        uc: 1,
        cp: 1252,
    };
    let mut p = Parser {
        stack: Vec::new(),
        st: base,
        ansi_cp: 1252,
        fonts: HashMap::new(),
        font_no: 0,
        spans: Vec::new(),
        bytes: Vec::new(),
        skip_chars: 0,
        outline: None,
        blocks: Vec::new(),
        title: String::new(),
        author: String::new(),
    };
    // \title and \author are inside {\info ...}: go into its groups although info itself is skipped
    let mut in_info = 0usize;
    let mut upr: Option<usize> = None;

    let mut i = 0;
    let n = data.len();
    while i < n {
        let c = data[i];
        match c {
            b'{' => {
                p.flush_bytes();
                p.stack.push(p.st);
                if upr == Some(p.stack.len() - 1) {
                    // the first group in \upr is the ANSI copy, skip it
                    p.st.dest = Dest::SkipAll;
                    upr = None;
                }
                i += 1;
            }
            b'}' => {
                p.flush_bytes();
                if let Some(s) = p.stack.pop() {
                    p.st = s;
                }
                if in_info > p.stack.len() {
                    in_info = 0;
                }
                i += 1;
            }
            b'\\' => {
                i += 1;
                if i >= n {
                    break;
                }
                let c2 = data[i];
                if c2.is_ascii_alphabetic() {
                    let start = i;
                    while i < n && data[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&data[start..i])
                        .unwrap_or("")
                        .to_string();
                    let mut num = None;
                    let nstart = i;
                    if i < n && (data[i] == b'-' || data[i].is_ascii_digit()) {
                        i += 1;
                        while i < n && data[i].is_ascii_digit() {
                            i += 1;
                        }
                        num = std::str::from_utf8(&data[nstart..i])
                            .ok()
                            .and_then(|s| s.parse::<i32>().ok());
                    }
                    if i < n && data[i] == b' ' {
                        i += 1;
                    }
                    if p.skip_chars > 0 && word != "u" {
                        // a control word in the replacement text of \u counts as one character too
                        p.skip_chars -= 1;
                        continue;
                    }
                    if word == "upr" {
                        upr = Some(p.stack.len());
                        continue;
                    }
                    if word == "ud" {
                        // {\*\ud ...}: takes over the destination of the \upr group around it
                        if let Some(parent) = p.stack.last() {
                            p.st.dest = parent.dest;
                        }
                        continue;
                    }
                    if word == "info" {
                        in_info = p.stack.len();
                        p.st.dest = Dest::Skip;
                        continue;
                    }
                    if p.st.dest == Dest::SkipAll {
                        continue;
                    }
                    if (word == "title" || word == "author") && in_info > 0 {
                        p.st.dest = if word == "title" {
                            Dest::Title
                        } else {
                            Dest::Author
                        };
                        continue;
                    }
                    if p.st.dest == Dest::Skip {
                        continue;
                    }
                    p.word(&word, num);
                } else {
                    i += 1;
                    if c2 != b'\'' {
                        p.flush_bytes();
                    }
                    match c2 {
                        b'\'' => {
                            if i + 2 <= n {
                                let hex = std::str::from_utf8(&data[i..i + 2]).unwrap_or("");
                                i += 2;
                                if let Ok(v) = u8::from_str_radix(hex, 16) {
                                    if p.skip_chars > 0 {
                                        p.skip_chars -= 1;
                                    } else if matches!(
                                        p.st.dest,
                                        Dest::Text | Dest::Title | Dest::Author
                                    ) {
                                        p.bytes.push(v);
                                    }
                                }
                            }
                        }
                        b'*' => {
                            // an unknown "\*" destination: skip the whole group
                            p.st.dest = Dest::Skip;
                        }
                        b'\n' | b'\r' => {
                            if p.st.dest != Dest::Skip {
                                p.par();
                            }
                        }
                        b'~' => p.text("\u{a0}"),
                        b'_' => p.text("-"),
                        b'-' => {}
                        b'\\' | b'{' | b'}' => {
                            p.flush_bytes();
                            if p.skip_chars > 0 {
                                p.skip_chars -= 1;
                            } else {
                                p.text(&(c2 as char).to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
            b'\r' | b'\n' => i += 1,
            _ => {
                // a run of plain characters
                let start = i;
                while i < n && !matches!(data[i], b'\\' | b'{' | b'}' | b'\r' | b'\n') {
                    i += 1;
                }
                let mut chunk = &data[start..i];
                while p.skip_chars > 0 && !chunk.is_empty() {
                    chunk = &chunk[1..];
                    p.skip_chars -= 1;
                }
                if !chunk.is_empty() && matches!(p.st.dest, Dest::Text | Dest::Title | Dest::Author)
                {
                    p.bytes.extend_from_slice(chunk);
                }
            }
        }
    }
    p.par();

    if p.blocks.is_empty() {
        return Err(tr(
            "No text found in this RTF",
            "Không tìm thấy nội dung chữ trong RTF",
        )
        .into());
    }
    let title = {
        let t = p.title.trim().to_string();
        if t.is_empty() {
            textbook::file_stem(path)
        } else {
            t
        }
    };
    let blocks = std::mem::take(&mut p.blocks);
    Ok(Book {
        id: String::new(),
        title: title.clone(),
        author: p.author.trim().to_string(),
        format: "rtf".into(),
        path: path.to_string(),
        chapters: textbook::split_chapters(blocks, &title),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textbook::block_text;

    #[test]
    fn parses_rtf() {
        let dir = std::env::temp_dir().join("reader-rtf-test.rtf");
        let src = r"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fnil\fcharset0 Arial;}}{\info{\title S\u225?ch}{\author A}}
{\*\generator X;}\pard\outlinelevel0 Ch\u432?\u417?ng 1\par
\pard Xin {\b ch\u224?o} caf\'e9\line hai\par
\pard\outlinelevel0 Ch\u432?\u417?ng 2\par\pard Ba\par}";
        std::fs::write(&dir, src).unwrap();
        let b = parse(dir.to_str().unwrap()).unwrap();
        assert_eq!(b.title, "Sách");
        assert_eq!(b.author, "A");
        assert_eq!(b.chapters.len(), 2);
        assert_eq!(b.chapters[0].title, "Chương 1");
        let p = &b.chapters[0].blocks[1];
        assert_eq!(block_text(p), "Xin chào café\nhai");
        assert!(p.s[1].b);
    }
}
