//! Reads FictionBook 2 (.fb2, .fb2.zip): every <section> with a title is a chapter.

use crate::model::{Block, Book, Chapter, Span};
use crate::textbook::{self, push, LINE};
use crate::{lang::tr, trf};
use roxmltree::Node;
use std::io::Read;

fn read_bytes(path: &str) -> Result<Vec<u8>, String> {
    let data = std::fs::read(path)
        .map_err(|e| trf!("Cannot open file: {e}", "Không mở được file: {e}"))?;
    if !data.starts_with(b"PK") {
        return Ok(data);
    }
    // .fb2.zip / .fbz: take the first .fb2 in the archive
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data))
        .map_err(|e| trf!("Broken archive: {e}", "File nén hỏng: {e}"))?;
    let name = (0..zip.len())
        .filter_map(|i| zip.by_index(i).ok().map(|f| f.name().to_string()))
        .find(|n| n.to_lowercase().ends_with(".fb2"))
        .ok_or_else(|| {
            tr(
                "No .fb2 file in the archive",
                "Không thấy file .fb2 trong gói nén",
            )
        })?;
    let mut buf = Vec::new();
    zip.by_name(&name)
        .map_err(|e| e.to_string())?
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    Ok(buf)
}

/// Decodes as the `encoding="..."` at the start of the XML says.
fn decode(bytes: &[u8]) -> String {
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(bytes) {
        return enc
            .decode_without_bom_handling(&bytes[bom..])
            .0
            .into_owned();
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_lowercase();
    if let Some(pos) = head.find("encoding=") {
        let rest = &head[pos + 9..];
        let q = rest.chars().next().unwrap_or('"');
        let label: String = rest.chars().skip(1).take_while(|&c| c != q).collect();
        if let Some(enc) = encoding_rs::Encoding::for_label(label.trim().as_bytes()) {
            if enc != encoding_rs::UTF_8 {
                return enc.decode_without_bom_handling(bytes).0.into_owned();
            }
        }
    }
    textbook::decode_guess(bytes)
}

fn is(n: &Node, name: &str) -> bool {
    n.is_element() && n.tag_name().name() == name
}

fn child<'a, 'i>(n: &Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children().find(|c| is(c, name))
}

fn plain(n: &Node) -> String {
    let t: String = n
        .descendants()
        .filter(|d| d.is_text())
        .filter_map(|d| d.text())
        .collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text of a paragraph-like element (p, v, subtitle…), with its bold and italic.
fn inline(n: Node, b: bool, i: bool, out: &mut Vec<Span>) {
    for c in n.children() {
        if c.is_text() {
            let t = c.text().unwrap_or("").replace(['\n', '\r', '\t'], " ");
            push(out, &t, b, i);
        } else if c.is_element() {
            match c.tag_name().name() {
                "strong" => inline(c, true, i, out),
                "emphasis" => inline(c, b, true, out),
                "image" | "binary" => {}
                _ => inline(c, b, i, out),
            }
        }
    }
}

fn para(k: &str, l: Option<u8>, n: Node) -> Option<Block> {
    let mut spans = Vec::new();
    inline(n, false, false, &mut spans);
    textbook::block(k, l, spans)
}

/// The p lines in a <title> → one heading block of several lines, and the title on one line.
fn title_block(n: Node, level: u8) -> Option<(Block, String)> {
    let lines: Vec<String> = n
        .children()
        .filter(|c| is(c, "p"))
        .map(|p| plain(&p))
        .filter(|t| !t.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }
    let block = textbook::text_block("h", Some(level), &lines.join(&LINE.to_string()))?;
    let mut title = lines[0].clone();
    for l in &lines[1..] {
        let sep = if title.ends_with(['.', ':', '!', '?', '—', '-']) {
            " "
        } else {
            ": "
        };
        title.push_str(sep);
        title.push_str(l);
    }
    Some((block, title))
}

struct Ctx {
    chapters: Vec<Chapter>,
    /// inside the notes: no new chapters
    flat: bool,
}

impl Ctx {
    fn cur(&mut self) -> &mut Chapter {
        if self.chapters.is_empty() {
            self.chapters.push(Chapter {
                title: String::new(),
                blocks: Vec::new(),
            });
        }
        self.chapters.last_mut().unwrap()
    }

    fn add(&mut self, b: Option<Block>) {
        if let Some(b) = b {
            self.cur().blocks.push(b);
        }
    }

    fn start(&mut self, block: Block, title: String) {
        if self.flat {
            self.add(Some(block));
            return;
        }
        let only_heads = self
            .chapters
            .last()
            .is_some_and(|c| c.blocks.iter().all(|b| b.k == "h"));
        if only_heads {
            // "Part 1" without text of its own → goes together with its first chapter
            let c = self.cur();
            c.title = title;
            c.blocks.push(block);
        } else {
            self.chapters.push(Chapter {
                title,
                blocks: vec![block],
            });
        }
    }

    /// Block content: p, poem, cite, epigraph, subtitle, table, section…
    fn content(&mut self, n: Node, depth: u8, quote: bool) {
        for c in n.children().filter(|c| c.is_element()) {
            let pk = if quote { "q" } else { "p" };
            match c.tag_name().name() {
                "title" => {} // section has done it already
                "p" => self.add(para(pk, None, c)),
                "subtitle" => self.add(para("h", Some((depth + 2).min(6)), c)),
                "text-author" => self.add(para("q", None, c)),
                "empty-line" | "image" => {}
                "epigraph" | "cite" | "annotation" => self.content(c, depth, true),
                "poem" => self.poem(c, depth),
                "table" => {
                    for tr in c.children().filter(|x| is(x, "tr")) {
                        let cells: Vec<String> = tr
                            .children()
                            .filter(|x| x.is_element())
                            .map(|x| plain(&x))
                            .collect();
                        self.add(textbook::text_block(pk, None, &cells.join(" | ")));
                    }
                }
                "section" => self.section(c, depth + 1),
                _ => self.content(c, depth, quote),
            }
        }
    }

    fn poem(&mut self, n: Node, depth: u8) {
        for c in n.children().filter(|c| c.is_element()) {
            match c.tag_name().name() {
                "title" => {
                    if let Some((b, _)) = title_block(c, (depth + 2).min(6)) {
                        self.add(Some(b));
                    }
                }
                "stanza" => {
                    let mut spans = Vec::new();
                    for v in c.children().filter(|x| is(x, "v")) {
                        if !spans.is_empty() {
                            push(&mut spans, &LINE.to_string(), false, false);
                        }
                        inline(v, false, false, &mut spans);
                    }
                    self.add(textbook::block("q", None, spans));
                }
                "epigraph" => self.content(c, depth, true),
                "text-author" => self.add(para("q", None, c)),
                _ => {}
            }
        }
    }

    fn section(&mut self, n: Node, depth: u8) {
        let level = (depth + 1).min(6);
        // a section without a title joins the current chapter
        if let Some((block, title)) = child(&n, "title").and_then(|t| title_block(t, level)) {
            self.start(block, title);
        }
        self.content(n, depth, false);
    }
}

pub fn parse(path: &str) -> Result<Book, String> {
    let bytes = read_bytes(path)?;
    let xml = decode(&bytes);
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(&xml, opts)
        .map_err(|e| trf!("Invalid FB2: {e}", "FB2 lỗi: {e}"))?;
    let root = doc.root_element();

    let mut title = String::new();
    let mut authors: Vec<String> = Vec::new();
    if let Some(info) = child(&root, "description").and_then(|d| child(&d, "title-info")) {
        if let Some(t) = child(&info, "book-title") {
            title = plain(&t);
        }
        for a in info.children().filter(|c| is(c, "author")) {
            let parts: Vec<String> = ["first-name", "middle-name", "last-name"]
                .iter()
                .filter_map(|k| child(&a, k).map(|x| plain(&x)))
                .filter(|s| !s.is_empty())
                .collect();
            let name = if parts.is_empty() {
                child(&a, "nickname").map(|x| plain(&x)).unwrap_or_default()
            } else {
                parts.join(" ")
            };
            if !name.is_empty() {
                authors.push(name);
            }
        }
    }
    if title.is_empty() {
        title = textbook::file_stem(path);
    }

    let mut ctx = Ctx {
        chapters: Vec::new(),
        flat: false,
    };
    let mut main_end = None;
    for (bi, body) in root.children().filter(|c| is(c, "body")).enumerate() {
        let notes = bi > 0
            || body
                .attribute("name")
                .is_some_and(|n| n == "notes" || n == "comments");
        if notes {
            main_end.get_or_insert(ctx.chapters.len());
            let t = child(&body, "title")
                .map(|t| plain(&t))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| tr("Notes", "Chú thích").into());
            ctx.flat = false;
            ctx.chapters.push(Chapter {
                title: t.clone(),
                blocks: textbook::text_block("h", Some(1), &t).into_iter().collect(),
            });
            ctx.flat = true;
            for s in body.children().filter(|c| is(c, "section")) {
                // the title of a note is only a number → bold text instead of a large heading
                if let Some(t) = child(&s, "title") {
                    let txt = plain(&t);
                    ctx.add(textbook::block(
                        "p",
                        None,
                        vec![Span {
                            t: txt,
                            b: true,
                            i: false,
                        }],
                    ));
                }
                ctx.content(s, 1, false);
            }
            continue;
        }
        if let Some((b, _)) = child(&body, "title").and_then(|t| title_block(t, 1)) {
            ctx.add(Some(b));
        }
        // by the standard a body holds only sections, but many files also have <p> outside them
        ctx.content(body, 0, false);
    }

    let mut chapters = ctx.chapters;
    let main_end = main_end.unwrap_or(chapters.len());
    if main_end == 1 {
        // no section has a title: split by subheadings or by length
        let first = chapters.remove(0);
        let mut split = textbook::split_chapters(first.blocks, &title);
        split.extend(chapters);
        chapters = split;
    }
    let chapters = textbook::finish(chapters, &title);
    if chapters.is_empty() {
        return Err(tr(
            "No text found in this FB2",
            "Không tìm thấy nội dung chữ trong FB2",
        )
        .into());
    }
    Ok(Book {
        id: String::new(),
        title,
        author: authors.join(", "),
        format: "fb2".into(),
        path: path.to_string(),
        chapters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textbook::block_text;

    #[test]
    fn parses_fb2() {
        let src = r##"<?xml version="1.0" encoding="utf-8"?>
<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:l="http://www.w3.org/1999/xlink">
<description><title-info><author><first-name>Nam</first-name><last-name>Cao</last-name></author><book-title>Chí Phèo</book-title></title-info></description>
<body><title><p>Chí Phèo</p></title>
<section><title><p>Phần 1</p></title>
  <section><title><p>Chương 1</p><p>Mở đầu</p></title><p>Hắn <emphasis>vừa đi</emphasis> vừa chửi.</p>
    <poem><stanza><v>Dòng một</v><v>Dòng hai</v></stanza></poem></section>
  <section><title><p>Chương 2</p></title><p>Đoạn <strong>hai</strong><a l:href="#n1" type="note">[1]</a>.</p></section>
</section></body>
<body name="notes"><section id="n1"><title><p>1</p></title><p>Chú thích một.</p></section></body>
</FictionBook>"##;
        let path = std::env::temp_dir().join("reader-test.fb2");
        std::fs::write(&path, src).unwrap();
        let b = parse(path.to_str().unwrap()).unwrap();
        assert_eq!(b.title, "Chí Phèo");
        assert_eq!(b.author, "Nam Cao");
        let titles: Vec<&str> = b.chapters.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Chương 1: Mở đầu", "Chương 2", "Notes"]);
        let c1 = &b.chapters[0].blocks;
        assert_eq!(block_text(&c1[0]), "Chí Phèo");
        assert_eq!(block_text(&c1[2]), "Chương 1\nMở đầu");
        assert!(c1[3].s[1].i);
        assert_eq!(block_text(&c1[4]), "Dòng một\nDòng hai");
        assert_eq!(block_text(&b.chapters[1].blocks[1]), "Đoạn hai[1].");
    }
}
