//! Reads EPUB 2/3: container.xml → OPF → spine and table of contents → blocks of text.

use crate::model::{Block, Book, Chapter, Span};
use crate::{lang::tr, trf};
use ego_tree::NodeRef;
use scraper::{Html, Node, Selector};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

type Zip = zip::ZipArchive<File>;

fn read_entry(zip: &mut Zip, name: &str) -> Option<Vec<u8>> {
    let mut f = zip.by_name(name).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn read_text(zip: &mut Zip, name: &str) -> Option<String> {
    read_entry(zip, name).map(|b| {
        let s = String::from_utf8_lossy(&b).into_owned();
        s.trim_start_matches('\u{feff}').to_string()
    })
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Joins `href` (relative) to the folder `base`, following `..` and `.`.
fn resolve(base: &str, href: &str) -> String {
    let href = percent_decode(href);
    let mut parts: Vec<&str> = if href.starts_with('/') {
        Vec::new()
    } else {
        base.split('/').filter(|p| !p.is_empty()).collect()
    };
    for p in href.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    parts.join("/")
}

fn dir_of(path: &str) -> String {
    match path.rfind('/') {
        Some(i) => path[..i].to_string(),
        None => String::new(),
    }
}

fn split_frag(href: &str) -> (&str, Option<&str>) {
    match href.find('#') {
        Some(i) => (&href[..i], Some(&href[i + 1..])),
        None => (href, None),
    }
}

fn xml_opts() -> roxmltree::ParsingOptions {
    roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    }
}

struct ManifestItem {
    href: String,
    media: String,
    props: String,
}

/// One line of the table of contents: (resolved file path, fragment, title).
type TocEntry = (String, Option<String>, String);

pub fn parse(path: &str) -> Result<Book, String> {
    let file =
        File::open(path).map_err(|e| trf!("Cannot open file: {e}", "Không mở được file: {e}"))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| trf!("Broken EPUB: {e}", "EPUB hỏng: {e}"))?;

    // 1. container.xml → OPF
    let container = read_text(&mut zip, "META-INF/container.xml").ok_or_else(|| {
        tr(
            "Missing META-INF/container.xml",
            "Thiếu META-INF/container.xml",
        )
    })?;
    let cdoc = roxmltree::Document::parse_with_options(&container, xml_opts())
        .map_err(|e| trf!("Invalid container.xml: {e}", "container.xml lỗi: {e}"))?;
    let opf_path = cdoc
        .descendants()
        .find(|n| n.tag_name().name() == "rootfile")
        .and_then(|n| n.attribute("full-path"))
        .ok_or_else(|| tr("rootfile not found", "Không tìm thấy rootfile"))?
        .to_string();
    let opf_dir = dir_of(&opf_path);

    // 2. OPF
    let opf = read_text(&mut zip, &opf_path)
        .ok_or_else(|| tr("Cannot read OPF", "Không đọc được OPF"))?;
    let odoc = roxmltree::Document::parse_with_options(&opf, xml_opts())
        .map_err(|e| trf!("Invalid OPF: {e}", "OPF lỗi: {e}"))?;

    let mut title = String::new();
    let mut author = String::new();
    let mut manifest: HashMap<String, ManifestItem> = HashMap::new();
    let mut spine: Vec<String> = Vec::new();
    let mut ncx_id: Option<String> = None;

    for n in odoc.descendants() {
        match n.tag_name().name() {
            "title" if title.is_empty() => title = n.text().unwrap_or("").trim().to_string(),
            "creator" if author.is_empty() => author = n.text().unwrap_or("").trim().to_string(),
            "item" => {
                if let (Some(id), Some(href)) = (n.attribute("id"), n.attribute("href")) {
                    manifest.insert(
                        id.to_string(),
                        ManifestItem {
                            href: resolve(&opf_dir, href),
                            media: n.attribute("media-type").unwrap_or("").to_string(),
                            props: n.attribute("properties").unwrap_or("").to_string(),
                        },
                    );
                }
            }
            "spine" => ncx_id = n.attribute("toc").map(|s| s.to_string()),
            "itemref" => {
                if let Some(id) = n.attribute("idref") {
                    spine.push(id.to_string());
                }
            }
            _ => {}
        }
    }

    // 3. Table of contents: nav (EPUB 3) first, then NCX (EPUB 2)
    let mut toc: Vec<TocEntry> = Vec::new();
    if let Some(nav) = manifest
        .values()
        .find(|m| m.props.split_whitespace().any(|p| p == "nav"))
    {
        if let Some(html) = read_text(&mut zip, &nav.href) {
            toc = parse_nav(&html, &dir_of(&nav.href));
        }
    }
    if toc.is_empty() {
        let ncx = ncx_id.as_ref().and_then(|id| manifest.get(id)).or_else(|| {
            manifest
                .values()
                .find(|m| m.media == "application/x-dtbncx+xml")
        });
        if let Some(ncx) = ncx {
            if let Some(xml) = read_text(&mut zip, &ncx.href) {
                toc = parse_ncx(&xml, &dir_of(&ncx.href));
            }
        }
    }

    // Titles by file, and the anchors that split one file into chapters
    let mut file_title: HashMap<String, String> = HashMap::new();
    let mut anchors: HashMap<String, HashMap<String, String>> = HashMap::new();
    for (file, frag, t) in &toc {
        match frag {
            None => {
                file_title.entry(file.clone()).or_insert_with(|| t.clone());
            }
            Some(f) => {
                anchors
                    .entry(file.clone())
                    .or_default()
                    .entry(f.clone())
                    .or_insert_with(|| t.clone());
            }
        }
    }

    // 4. Read each file of the spine
    let mut chapters: Vec<Chapter> = Vec::new();
    for idref in &spine {
        let Some(item) = manifest.get(idref) else {
            continue;
        };
        if !(item.media.contains("html")
            || item.href.ends_with("htm")
            || item.href.ends_with("html"))
        {
            continue;
        }
        let Some(html) = read_text(&mut zip, &item.href) else {
            continue;
        };
        let empty = HashMap::new();
        let file_anchors = anchors.get(&item.href).unwrap_or(&empty);
        let segments = extract(&html, file_anchors, false);
        add_segments(&mut chapters, segments, file_title.get(&item.href).cloned());
    }

    for (n, c) in (1..).zip(chapters.iter_mut()) {
        if c.title.trim().is_empty() {
            c.title = trf!("Part {n}", "Phần {n}");
        }
    }

    if chapters.is_empty() {
        return Err(tr(
            "No text found in this EPUB",
            "Không tìm thấy nội dung chữ trong EPUB",
        )
        .into());
    }

    if title.is_empty() {
        title = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| tr("Untitled", "Không tên").into());
    }

    Ok(Book {
        id: String::new(),
        title,
        author,
        format: "epub".into(),
        path: path.to_string(),
        chapters,
    })
}

/// Adds the segments to the chapters; a segment without a title joins the chapter before it.
pub(crate) fn add_segments(
    chapters: &mut Vec<Chapter>,
    segments: Vec<(Option<String>, Vec<Block>)>,
    first_title: Option<String>,
) {
    for (i, (seg_title, blocks)) in segments.into_iter().enumerate() {
        if blocks.is_empty() {
            continue;
        }
        let title = seg_title
            .or_else(|| if i == 0 { first_title.clone() } else { None })
            .or_else(|| {
                blocks
                    .iter()
                    .find(|b| b.k == "h")
                    .map(block_text)
                    .filter(|t| t.chars().count() < 120)
            });
        match title {
            Some(t) => chapters.push(Chapter { title: t, blocks }),
            None => {
                // A file without a title (Calibre cuts files into small ones, for example) joins the chapter before it
                if let Some(prev) = chapters.last_mut() {
                    prev.blocks.extend(blocks);
                } else {
                    chapters.push(Chapter {
                        title: String::new(),
                        blocks,
                    });
                }
            }
        }
    }
}

fn block_text(b: &Block) -> String {
    b.s.iter()
        .map(|s| s.t.as_str())
        .collect::<String>()
        .trim()
        .to_string()
}

fn parse_nav(html: &str, base: &str) -> Vec<TocEntry> {
    let doc = Html::parse_document(html);
    let nav_sel = Selector::parse("nav").unwrap();
    let a_sel = Selector::parse("a[href]").unwrap();
    let navs: Vec<_> = doc.select(&nav_sel).collect();
    let toc_nav = navs
        .iter()
        .find(|n| {
            n.value()
                .attrs()
                .any(|(k, v)| k.ends_with("type") && v.split_whitespace().any(|t| t == "toc"))
        })
        .or(navs.first());
    let Some(nav) = toc_nav else {
        return Vec::new();
    };
    nav.select(&a_sel)
        .filter_map(|a| {
            let href = a.value().attr("href")?;
            let text = normalize_ws(&a.text().collect::<String>());
            if text.is_empty() {
                return None;
            }
            let (file, frag) = split_frag(href);
            Some((resolve(base, file), frag.map(percent_decode), text))
        })
        .collect()
}

fn parse_ncx(xml: &str, base: &str) -> Vec<TocEntry> {
    let Ok(doc) = roxmltree::Document::parse_with_options(xml, xml_opts()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for np in doc
        .descendants()
        .filter(|n| n.tag_name().name() == "navPoint")
    {
        let label = np
            .children()
            .find(|c| c.tag_name().name() == "navLabel")
            .and_then(|l| l.descendants().find(|c| c.tag_name().name() == "text"))
            .and_then(|t| t.text())
            .map(normalize_ws)
            .unwrap_or_default();
        let src = np
            .children()
            .find(|c| c.tag_name().name() == "content")
            .and_then(|c| c.attribute("src"));
        if let Some(src) = src {
            if !label.is_empty() {
                let (file, frag) = split_frag(src);
                out.push((resolve(base, file), frag.map(percent_decode), label));
            }
        }
    }
    out
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------------------
// Blocks of text out of XHTML

#[derive(Clone, Copy, Default)]
struct Style {
    b: bool,
    i: bool,
}

struct Walker<'a> {
    anchors: &'a HashMap<String, String>,
    segments: Vec<(Option<String>, Vec<Block>)>,
    cur: Vec<Span>,
    kinds: Vec<(&'static str, Option<u8>)>,
    pre: usize,
    /// split at <mbp:pagebreak> (MOBI)
    breaks: bool,
}

const SKIP: &[&str] = &[
    "script", "style", "head", "title", "svg", "math", "img", "image", "object", "iframe", "audio",
    "video", "noscript", "button", "input", "select", "textarea",
];
const BLOCK: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "body",
    "header",
    "footer",
    "aside",
    "nav",
    "main",
    "figure",
    "figcaption",
    "ul",
    "ol",
    "dl",
    "dd",
    "dt",
    "table",
    "tbody",
    "thead",
    "tr",
    "td",
    "th",
    "hr",
    "center",
    "address",
    "details",
    "summary",
];

impl<'a> Walker<'a> {
    fn kind(&self) -> (&'static str, Option<u8>) {
        *self.kinds.last().unwrap_or(&("p", None))
    }

    fn push_text(&mut self, text: &str, st: Style) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.cur.last_mut() {
            if last.b == st.b && last.i == st.i {
                last.t.push_str(text);
                return;
            }
        }
        self.cur.push(Span {
            t: text.to_string(),
            b: st.b,
            i: st.i,
        });
    }

    fn flush(&mut self) {
        if self.cur.is_empty() {
            return;
        }
        let spans = std::mem::take(&mut self.cur);
        let (k, l) = self.kind();
        let keep_ws = k == "pre";
        let mut out: Vec<Span> = Vec::new();
        let mut prev_space = true; // no space at the start of a block
        for sp in spans {
            let mut t = String::with_capacity(sp.t.len());
            if keep_ws {
                t = sp.t.replace('\u{a0}', " ").replace('\u{2028}', "\n");
            } else {
                for ch in sp.t.chars() {
                    match ch {
                        // a line break from <br>
                        '\u{2028}' => {
                            while t.ends_with(' ') {
                                t.pop();
                            }
                            t.push('\n');
                            prev_space = true;
                        }
                        c if c.is_whitespace() => {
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
            }
            if !t.is_empty() {
                out.push(Span {
                    t,
                    b: sp.b,
                    i: sp.i,
                });
            }
        }
        // no space at the end of a block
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
        if out.iter().all(|s| s.t.trim().is_empty()) {
            return;
        }
        // a heading is bold already, not in parts
        if k == "h" {
            for s in &mut out {
                s.b = false;
            }
        }
        self.segments.last_mut().unwrap().1.push(Block {
            k: k.to_string(),
            l,
            s: out,
        });
    }

    fn walk(&mut self, node: NodeRef<Node>, st: Style) {
        match node.value() {
            Node::Text(t) => {
                if self.pre > 0 {
                    self.push_text(&t[..], st);
                } else {
                    self.push_text(&t.replace('\n', " "), st);
                }
            }
            Node::Element(e) => {
                let name = e.name();
                if SKIP.contains(&name) {
                    return;
                }
                if self.breaks && name.ends_with("pagebreak") {
                    self.flush();
                    if self.segments.last().is_some_and(|s| !s.1.is_empty()) {
                        self.segments.push((None, Vec::new()));
                    }
                    return;
                }
                if let Some(id) = e.attr("id") {
                    if let Some(t) = self.anchors.get(id) {
                        self.flush();
                        let has_content = self
                            .segments
                            .last()
                            .map(|s| !s.1.is_empty())
                            .unwrap_or(false);
                        if has_content
                            || self.segments.last().map(|s| s.0.is_some()).unwrap_or(false)
                        {
                            self.segments.push((Some(t.clone()), Vec::new()));
                        } else if let Some(last) = self.segments.last_mut() {
                            last.0 = Some(t.clone());
                        }
                    }
                }
                let mut st = st;
                let heading = match name {
                    "h1" => Some(1),
                    "h2" => Some(2),
                    "h3" => Some(3),
                    "h4" => Some(4),
                    "h5" => Some(5),
                    "h6" => Some(6),
                    _ => None,
                };
                let block_kind: Option<(&'static str, Option<u8>)> = if let Some(l) = heading {
                    Some(("h", Some(l)))
                } else {
                    match name {
                        "li" => Some(("li", None)),
                        "pre" => Some(("pre", None)),
                        "blockquote" => Some(("q", None)),
                        n if BLOCK.contains(&n) => {
                            let (k, l) = self.kind();
                            // p/div inside li/blockquote keep the kind of their parent
                            Some(if k == "h" { ("p", None) } else { (k, l) })
                        }
                        _ => None,
                    }
                };
                match name {
                    "br" => {
                        self.push_text("\u{2028}", st);
                        return;
                    }
                    "b" | "strong" => st.b = true,
                    "i" | "em" | "cite" | "var" | "dfn" => st.i = true,
                    _ => {}
                }
                // classes such as "bold" and "italic" are common in generated EPUBs
                if let Some(cls) = e.attr("class") {
                    let c = cls.to_ascii_lowercase();
                    if c.contains("bold") || c.contains("strong") {
                        st.b = true;
                    }
                    if c.contains("italic") || c.contains("emph") {
                        st.i = true;
                    }
                }
                if let Some(kind) = block_kind {
                    self.flush();
                    self.kinds.push(kind);
                    if name == "pre" {
                        self.pre += 1;
                    }
                    for c in node.children() {
                        self.walk(c, st);
                    }
                    self.flush();
                    if name == "pre" {
                        self.pre -= 1;
                    }
                    self.kinds.pop();
                } else {
                    for c in node.children() {
                        self.walk(c, st);
                    }
                }
            }
            _ => {
                for c in node.children() {
                    self.walk(c, st);
                }
            }
        }
    }
}

pub(crate) fn extract(
    html: &str,
    anchors: &HashMap<String, String>,
    breaks: bool,
) -> Vec<(Option<String>, Vec<Block>)> {
    let doc = Html::parse_document(html);
    let body_sel = Selector::parse("body").unwrap();
    let mut w = Walker {
        anchors,
        segments: vec![(None, Vec::new())],
        cur: Vec::new(),
        kinds: Vec::new(),
        pre: 0,
        breaks,
    };
    match doc.select(&body_sel).next() {
        Some(body) => {
            for c in body.children() {
                w.walk(c, Style::default());
            }
        }
        None => {
            for c in doc.tree.root().children() {
                w.walk(c, Style::default());
            }
        }
    }
    w.flush();
    w.segments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_paths() {
        assert_eq!(resolve("OEBPS", "Text/ch1.xhtml"), "OEBPS/Text/ch1.xhtml");
        assert_eq!(
            resolve("OEBPS/Text", "../Images/a%20b.png"),
            "OEBPS/Images/a b.png"
        );
        assert_eq!(resolve("", "ch1.xhtml"), "ch1.xhtml");
    }

    #[test]
    fn extracts_blocks() {
        let html = r#"<html><body><h1>Chương 1</h1>
            <p>Xin   <b>chào</b> thế<br/>giới</p>
            <ul><li><p>Một</p></li><li>Hai</li></ul>
            <h2 id="s2">Mục 2</h2><p>Nội dung</p></body></html>"#;
        let mut anchors = HashMap::new();
        anchors.insert("s2".to_string(), "Mục 2".to_string());
        let segs = extract(html, &anchors, false);
        assert_eq!(segs.len(), 2);
        let b = &segs[0].1;
        assert_eq!(b[0].k, "h");
        assert_eq!(block_text(&b[1]), "Xin chào thế\ngiới");
        assert!(b[1].s[1].b);
        assert_eq!(b[2].k, "li");
        assert_eq!(block_text(&b[2]), "Một");
        assert_eq!(b[3].k, "li");
        assert_eq!(segs[1].0.as_deref(), Some("Mục 2"));
    }
}
