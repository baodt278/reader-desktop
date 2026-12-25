//! Reads MOBI / PRC (Mobipocket without DRM): unpacks PalmDOC or HUFF/CDIC,
//! builds the table of contents from the `filepos` links, then takes the blocks out as for EPUB.

use crate::epub;
use crate::model::Book;
use crate::textbook;
use crate::{lang::tr, trf};
use scraper::{Html, Selector};
use std::collections::{BTreeSet, HashMap};

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|b| u16::from_be_bytes([b[0], b[1]]))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn palmdoc(data: &[u8], out: &mut Vec<u8>) {
    let start = out.len();
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        i += 1;
        match c {
            0x01..=0x08 => {
                let end = (i + c as usize).min(data.len());
                out.extend_from_slice(&data[i..end]);
                i = end;
            }
            0x00 | 0x09..=0x7f => out.push(c),
            0x80..=0xbf => {
                let Some(&c2) = data.get(i) else { break };
                i += 1;
                let v = ((c as usize) << 8) | c2 as usize;
                let dist = (v >> 3) & 0x7ff;
                let len = (v & 7) + 3;
                if dist == 0 || dist > out.len() - start {
                    continue;
                }
                for _ in 0..len {
                    out.push(out[out.len() - dist]);
                }
            }
            _ => {
                out.push(b' ');
                out.push(c ^ 0x80);
            }
        }
    }
}

/// Size of the trailing data of a text record (by the extra flags).
fn trailing_size(rec: &[u8], flags: u16) -> usize {
    let mut size = 0usize;
    let mut f = flags >> 1;
    while f != 0 {
        if f & 1 != 0 {
            let end = rec.len().saturating_sub(size);
            let mut num = 0usize;
            for &v in &rec[end.saturating_sub(4)..end] {
                if v & 0x80 != 0 {
                    num = 0;
                }
                num = (num << 7) | (v & 0x7f) as usize;
            }
            size += num;
        }
        f >>= 1;
    }
    if flags & 1 != 0 {
        let end = rec.len().saturating_sub(size);
        if end > 0 {
            size += (rec[end - 1] & 3) as usize + 1;
        }
    }
    size.min(rec.len())
}

// ---------------------------------------------------------------------------
// HUFF/CDIC (books made with Kindle Publisher)

struct Huff {
    dict1: Vec<(u32, bool, u32)>,
    mincode: [u64; 33],
    maxcode: [u64; 33],
    dict: Vec<(Vec<u8>, bool)>,
}

impl Huff {
    fn new(huff: &[u8], cdics: &[&[u8]]) -> Result<Huff, String> {
        if huff.get(0..4) != Some(b"HUFF") {
            return Err(tr("Broken HUFF table", "Bảng HUFF hỏng").into());
        }
        let off1 = u32_at(huff, 8).ok_or("HUFF")? as usize;
        let off2 = u32_at(huff, 12).ok_or("HUFF")? as usize;
        let mut dict1 = Vec::with_capacity(256);
        for i in 0..256 {
            let v = u32_at(huff, off1 + i * 4).ok_or("HUFF")?;
            let codelen = v & 0x1f;
            let term = v & 0x80 != 0;
            let maxcode = v >> 8;
            let maxcode = if codelen == 0 {
                0
            } else {
                (((maxcode as u64 + 1) << (32 - codelen)) - 1) as u32
            };
            dict1.push((codelen, term, maxcode));
        }
        let mut mincode = [0u64; 33];
        let mut maxcode = [0u64; 33];
        for l in 1..=32usize {
            let lo = u32_at(huff, off2 + (l - 1) * 8).ok_or("HUFF")? as u64;
            let hi = u32_at(huff, off2 + (l - 1) * 8 + 4).ok_or("HUFF")? as u64;
            mincode[l] = lo << (32 - l);
            maxcode[l] = ((hi + 1) << (32 - l)).wrapping_sub(1);
        }
        let mut dict = Vec::new();
        for c in cdics {
            if c.get(0..4) != Some(b"CDIC") {
                return Err(tr("Broken CDIC table", "Bảng CDIC hỏng").into());
            }
            let hlen = u32_at(c, 4).ok_or("CDIC")? as usize;
            let total = u32_at(c, 8).ok_or("CDIC")? as usize;
            let bits = u32_at(c, 12).ok_or("CDIC")?;
            let n = (1usize << bits).min(total.saturating_sub(dict.len()));
            for j in 0..n {
                let off = u16_at(c, hlen + j * 2).ok_or("CDIC")? as usize;
                let blen = u16_at(c, hlen + off).ok_or("CDIC")? as usize;
                let s = c
                    .get(hlen + off + 2..hlen + off + 2 + (blen & 0x7fff))
                    .ok_or("CDIC")?;
                dict.push((s.to_vec(), blen & 0x8000 != 0));
            }
        }
        Ok(Huff {
            dict1,
            mincode,
            maxcode,
            dict,
        })
    }

    fn unpack(&mut self, data: &[u8], out: &mut Vec<u8>, depth: usize) {
        if depth > 32 {
            return;
        }
        let mut bitsleft = data.len() as i64 * 8;
        let mut buf = data.to_vec();
        buf.extend_from_slice(&[0u8; 8]);
        let read64 = |p: usize| u64::from_be_bytes(buf[p..p + 8].try_into().unwrap());
        let mut pos = 0usize;
        let mut x = read64(pos);
        let mut n: i32 = 32;
        loop {
            if n <= 0 {
                pos += 4;
                if pos + 8 > buf.len() {
                    break;
                }
                x = read64(pos);
                n += 32;
            }
            let code = (x >> n) & 0xffff_ffff;
            let (mut codelen, term, maxcode) = self.dict1[(code >> 24) as usize];
            let mut maxc = maxcode as u64;
            if !term {
                while codelen < 32 && code < self.mincode[codelen as usize] {
                    codelen += 1;
                }
                maxc = self.maxcode[codelen as usize];
            }
            if codelen == 0 {
                break;
            }
            n -= codelen as i32;
            bitsleft -= codelen as i64;
            if bitsleft < 0 {
                break;
            }
            let r = ((maxc.wrapping_sub(code)) >> (32 - codelen)) as usize;
            let Some((slice, flag)) = self.dict.get(r).cloned() else {
                break;
            };
            if flag {
                out.extend_from_slice(&slice);
            } else {
                let mut sub = Vec::new();
                self.unpack(&slice, &mut sub, depth + 1);
                out.extend_from_slice(&sub);
                self.dict[r] = (sub, true);
            }
        }
    }
}

// ---------------------------------------------------------------------------

struct Raw {
    text: Vec<u8>,
    utf8: bool,
    html: bool,
    title: String,
    author: String,
}

fn read_raw(data: &[u8]) -> Result<Raw, String> {
    let bad = || tr("Broken MOBI file", "File MOBI hỏng").to_string();
    let kind = data.get(60..68).ok_or_else(bad)?;
    let is_mobi = kind == b"BOOKMOBI";
    if !is_mobi && kind != b"TEXtREAd" {
        return Err(tr(
            "Not a MOBI/PRC file (AZW3/KFX are not supported yet)",
            "Không phải file MOBI/PRC (có thể là AZW3/KFX — chưa hỗ trợ)",
        )
        .into());
    }
    let count = u16_at(data, 76).ok_or_else(bad)? as usize;
    let mut offs = Vec::with_capacity(count + 1);
    for i in 0..count {
        offs.push(u32_at(data, 78 + i * 8).ok_or_else(bad)? as usize);
    }
    offs.push(data.len());
    let rec = |i: usize| -> &[u8] {
        match (offs.get(i), offs.get(i + 1)) {
            (Some(&a), Some(&b)) if a <= b && b <= data.len() => &data[a..b],
            _ => &[],
        }
    };

    let r0 = rec(0);
    let compression = u16_at(r0, 0).ok_or_else(bad)?;
    let text_len = u32_at(r0, 4).ok_or_else(bad)? as usize;
    let text_recs = u16_at(r0, 8).ok_or_else(bad)? as usize;
    let encryption = u16_at(r0, 12).unwrap_or(0);
    if encryption != 0 {
        return Err(tr(
            "This MOBI book is DRM-protected and cannot be opened",
            "Sách MOBI có DRM, không đọc được",
        )
        .into());
    }

    let mut utf8 = false;
    let mut extra_flags = 0u16;
    let mut title = String::from_utf8_lossy(&data[..32])
        .trim_end_matches('\0')
        .replace('_', " ");
    let mut author = String::new();
    let mut huff_first = 0usize;
    let mut huff_count = 0usize;
    if is_mobi && r0.get(16..20) == Some(b"MOBI") {
        let mlen = u32_at(r0, 20).unwrap_or(0) as usize;
        utf8 = u32_at(r0, 28) == Some(65001);
        let dec = |b: &[u8]| {
            if utf8 {
                String::from_utf8_lossy(b).into_owned()
            } else {
                encoding_rs::WINDOWS_1252
                    .decode_without_bom_handling(b)
                    .0
                    .into_owned()
            }
        };
        if let (Some(o), Some(l)) = (u32_at(r0, 84), u32_at(r0, 88)) {
            if let Some(b) = r0.get(o as usize..(o + l) as usize) {
                let t = dec(b);
                if !t.trim().is_empty() {
                    title = t;
                }
            }
        }
        huff_first = u32_at(r0, 112).unwrap_or(0) as usize;
        huff_count = u32_at(r0, 116).unwrap_or(0) as usize;
        if mlen >= 0xe4 {
            extra_flags = u16_at(r0, 242).unwrap_or(0);
        }
        // EXTH: 100 = author, 503 = title
        if u32_at(r0, 128).unwrap_or(0) & 0x40 != 0 {
            let e = 16 + mlen;
            if r0.get(e..e + 4) == Some(b"EXTH") {
                let n = u32_at(r0, e + 8).unwrap_or(0) as usize;
                let mut p = e + 12;
                let mut authors = Vec::new();
                for _ in 0..n {
                    let (Some(t), Some(l)) = (u32_at(r0, p), u32_at(r0, p + 4)) else {
                        break;
                    };
                    let l = l as usize;
                    if l < 8 {
                        break;
                    }
                    if let Some(b) = r0.get(p + 8..p + l) {
                        match t {
                            100 => authors.push(dec(b).trim().to_string()),
                            503 => title = dec(b),
                            _ => {}
                        }
                    }
                    p += l;
                }
                author = authors
                    .into_iter()
                    .filter(|a| !a.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
            }
        }
    }

    let mut text = Vec::with_capacity(text_len + 16);
    let mut huff = if compression == 17480 {
        let h = rec(huff_first);
        let cdics: Vec<&[u8]> = (1..huff_count).map(|i| rec(huff_first + i)).collect();
        Some(Huff::new(h, &cdics)?)
    } else {
        None
    };
    for i in 1..=text_recs {
        let r = rec(i);
        let r = &r[..r.len() - trailing_size(r, extra_flags)];
        match compression {
            1 => text.extend_from_slice(r),
            2 => palmdoc(r, &mut text),
            17480 => huff.as_mut().unwrap().unpack(r, &mut text, 0),
            c => {
                return Err(trf!(
                    "Unsupported MOBI compression ({c})",
                    "Kiểu nén MOBI không hỗ trợ ({c})"
                ))
            }
        }
    }
    if text_len > 0 && text.len() > text_len {
        text.truncate(text_len);
    }
    let html = is_mobi && {
        let head = &text[..text.len().min(4096)];
        head.windows(5).any(|w| w.eq_ignore_ascii_case(b"<html"))
            || head.windows(5).any(|w| w.eq_ignore_ascii_case(b"<body"))
    };
    Ok(Raw {
        text,
        utf8,
        html,
        title: title.trim().to_string(),
        author,
    })
}

/// Puts `<a id="fpN">` at the very byte the `filepos=N` links point to.
fn insert_anchors(text: &[u8]) -> Vec<u8> {
    let mut targets = BTreeSet::new();
    let pat = b"filepos=";
    let mut i = 0;
    while i + pat.len() < text.len() {
        if text[i..i + pat.len()].eq_ignore_ascii_case(pat) {
            let mut j = i + pat.len();
            while j < text.len() && (text[j] == b'"' || text[j] == b'\'') {
                j += 1;
            }
            let s = j;
            while j < text.len() && text[j].is_ascii_digit() {
                j += 1;
            }
            if let Some(v) = std::str::from_utf8(&text[s..j])
                .ok()
                .and_then(|x| x.parse::<usize>().ok())
            {
                if v < text.len() {
                    targets.insert(v);
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    let mut out = Vec::with_capacity(text.len() + targets.len() * 24);
    let mut last = 0;
    for t in targets {
        // a position in the middle of a tag moves back to the start of that tag
        let mut at = t;
        if let Some(lt) = text[last..t].iter().rposition(|&b| b == b'<') {
            let lt = last + lt;
            if !text[lt..t].contains(&b'>') {
                at = lt;
            }
        }
        out.extend_from_slice(&text[last..at]);
        out.extend_from_slice(format!("<a id=\"fp{t}\"></a>").as_bytes());
        last = at;
    }
    out.extend_from_slice(&text[last..]);
    out
}

fn looks_like_note(t: &str) -> bool {
    // "[1]", "[←12]", "*", "†"…: only digits and signs
    t.chars()
        .filter(|c| c.is_alphanumeric())
        .all(|c| c.is_ascii_digit())
        || t.chars().count() > 120
}

pub fn parse(path: &str) -> Result<Book, String> {
    let data = std::fs::read(path)
        .map_err(|e| trf!("Cannot open file: {e}", "Không mở được file: {e}"))?;
    let raw = read_raw(&data)?;
    let title = if raw.title.is_empty() {
        textbook::file_stem(path)
    } else {
        raw.title.clone()
    };

    let chapters = if raw.html {
        let bytes = insert_anchors(&raw.text);
        let html = if raw.utf8 {
            String::from_utf8_lossy(&bytes).into_owned()
        } else {
            encoding_rs::WINDOWS_1252
                .decode_without_bom_handling(&bytes)
                .0
                .into_owned()
        };

        // table of contents = the filepos links that have text, in the order of their targets
        let doc = Html::parse_document(&html);
        let sel = Selector::parse("a[filepos]").unwrap();
        let mut toc: Vec<(usize, String)> = Vec::new();
        for a in doc.select(&sel) {
            let Some(v) = a
                .value()
                .attr("filepos")
                .and_then(|v| v.trim_matches(['"', '\'']).parse::<usize>().ok())
            else {
                continue;
            };
            let t = a
                .text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if t.is_empty() || looks_like_note(&t) || toc.iter().any(|(x, _)| *x == v) {
                continue;
            }
            toc.push((v, t));
        }
        drop(doc);
        let anchors: HashMap<String, String> = if toc.len() >= 2 {
            toc.into_iter()
                .map(|(v, t)| (format!("fp{v}"), t))
                .collect()
        } else {
            HashMap::new()
        };
        let segments = epub::extract(&html, &anchors, anchors.is_empty());
        let mut chapters = Vec::new();
        epub::add_segments(&mut chapters, segments, None);
        if chapters.len() <= 1 {
            // no table of contents and no page breaks: split by h1–h3 or by length
            let blocks = chapters.into_iter().flat_map(|c| c.blocks).collect();
            textbook::split_chapters(blocks, &title)
        } else {
            textbook::finish(chapters, &title)
        }
    } else {
        // PalmDOC plain text
        let text = if raw.utf8 {
            String::from_utf8_lossy(&raw.text).into_owned()
        } else {
            textbook::decode_guess(&raw.text)
        };
        textbook::split_chapters(crate::txt::paragraphs(&text), &title)
    };

    if chapters.is_empty() {
        return Err(tr(
            "No text found in this MOBI",
            "Không tìm thấy nội dung chữ trong MOBI",
        )
        .into());
    }
    Ok(Book {
        id: String::new(),
        title,
        author: raw.author,
        format: "mobi".into(),
        path: path.to_string(),
        chapters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palmdoc_roundtrip() {
        // "abcabcabc": literal "abc" + back-ref dist 3 len 6
        let mut out = Vec::new();
        let v: u16 = (3 << 3) | (6 - 3);
        palmdoc(
            &[b'a', b'b', b'c', 0x80 | (v >> 8) as u8, v as u8, 0xc1],
            &mut out,
        );
        assert_eq!(out, b"abcabcabc A");
    }

    #[test]
    fn trailing_multibyte() {
        // the multibyte flag: last byte & 3 = 1 → drop 2 bytes
        assert_eq!(trailing_size(&[b'x', b'y', 0x01], 1), 2);
        // one trailing entry of length 3 (varint 0x83)
        assert_eq!(trailing_size(&[b'x', b'a', b'b', 0x83], 2), 3);
    }

    #[test]
    fn anchors_at_tag_start() {
        let t = b"<a filepos=00024>x</a><p>Hi</p>";
        let out = String::from_utf8(insert_anchors(t)).unwrap();
        assert_eq!(out, "<a filepos=00024>x</a><a id=\"fp24\"></a><p>Hi</p>");
    }
}
