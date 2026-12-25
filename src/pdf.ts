import * as pdfjs from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import type { Block, Book, Chapter } from "./types";
import { tr } from "./i18n";

pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;

interface Line {
  text: string;
  x: number;
  right: number;
  y: number;
  h: number;
  page: number;
}

const BULLET = /^\s*([•●▪■◦‣∙·\-–—*]|\d{1,3}[.)]|[a-zđ][.)])\s+/i;
const PAGE_NUM = /^\s*(trang|page)?\s*\d{1,4}(\s*(\/|of|trên)\s*\d{1,4})?\s*$/i;

function quantile(xs: number[], q: number): number {
  if (!xs.length) return 0;
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.floor(s.length * q))];
}
const median = (xs: number[]) => quantile(xs, 0.5);

export async function parsePdf(
  data: ArrayBuffer,
  path: string,
  onProgress?: (done: number, total: number) => void,
): Promise<Book> {
  const task = pdfjs.getDocument({ data: new Uint8Array(data) });
  const doc = await task.promise;
  const n = doc.numPages;

  // 1. Collect the text into lines
  const pages: Line[][] = [];
  for (let p = 1; p <= n; p++) {
    const page = await doc.getPage(p);
    const tc = await page.getTextContent();
    const lines: Line[] = [];
    let cur: Line | null = null;
    for (const it of tc.items as any[]) {
      if (typeof it.str !== "string") continue;
      const [, , c, d, x, y] = it.transform as number[];
      const h = Math.abs(it.height || Math.hypot(c, d)) || 10;
      const w = it.width || 0;
      if (!it.str.trim()) {
        if (cur && it.str.length) cur.text += " ";
        if (it.hasEOL && cur) {
          lines.push(cur);
          cur = null;
        }
        continue;
      }
      if (cur && Math.abs(cur.y - y) <= Math.max(cur.h, h) * 0.5) {
        const gap = x - cur.right;
        if (gap > h * 0.15 && !cur.text.endsWith(" ")) cur.text += " ";
        cur.text += it.str;
        cur.right = Math.max(cur.right, x + w);
        cur.h = Math.max(cur.h, h);
      } else {
        if (cur) lines.push(cur);
        cur = { text: it.str, x, right: x + w, y, h, page: p };
      }
      if (it.hasEOL && cur) {
        lines.push(cur);
        cur = null;
      }
    }
    if (cur) lines.push(cur);
    for (const l of lines) l.text = l.text.replace(/\s+/g, " ").trim();
    pages.push(lines.filter((l) => l.text));
    page.cleanup();
    if (onProgress && (p % 5 === 0 || p === n)) onProgress(p, n);
  }

  // 2. Drop repeated headers/footers and page numbers
  const norm = (s: string) => s.toLowerCase().replace(/\d+/g, "#").trim();
  const edgeCount = new Map<string, number>();
  for (const lines of pages) {
    const sorted = [...lines].sort((a, b) => b.y - a.y);
    const edges = new Set([...sorted.slice(0, 2), ...sorted.slice(-2)].map((l) => norm(l.text)));
    for (const e of edges) edgeCount.set(e, (edgeCount.get(e) ?? 0) + 1);
  }
  const repeatLimit = Math.max(3, n * 0.3);
  for (let i = 0; i < pages.length; i++) {
    const sorted = [...pages[i]].sort((a, b) => b.y - a.y);
    const edgeSet = new Set([...sorted.slice(0, 2), ...sorted.slice(-2)]);
    pages[i] = pages[i].filter((l) => {
      if (PAGE_NUM.test(l.text)) return false;
      if (!edgeSet.has(l)) return true;
      return (edgeCount.get(norm(l.text)) ?? 0) < repeatLimit;
    });
  }

  const all = pages.flat();
  if (all.reduce((s, l) => s + l.text.length, 0) < 50) {
    throw new Error(tr("This PDF has no text layer (probably a scan) and can't be read yet.", "PDF không có lớp chữ (có thể là bản scan), chưa đọc được."));
  }
  const bodyH = median(all.flatMap((l) => Array(Math.min(20, Math.ceil(l.text.length / 20))).fill(l.h)));
  // Not the median: in a story with much dialogue most lines are the indented first lines of a paragraph,
  // so the median would be the indent and not the real left margin.
  const left = quantile(all.map((l) => Math.round(l.x)), 0.1);
  const right = quantile(all.map((l) => Math.round(l.right)), 0.9);
  const width = Math.max(1, right - left);

  // pages where a chapter starts by the outline of the PDF: always break the paragraph there
  const marks = await outlineMarks(doc);
  const markPages = new Set(marks.map((m) => m.page));

  // 3. Join lines into paragraphs
  type PB = Block & { page: number; size: number };
  const blocks: PB[] = [];
  let cur: PB | null = null;
  let prev: Line | null = null;
  const flush = () => {
    if (cur && cur.s[0].t.trim()) blocks.push(cur);
    cur = null;
  };
  for (const l of all) {
    const isHeading = l.h > bodyH * 1.18 && l.text.length < 120;
    const bullet = BULLET.test(l.text);
    let newPara = !cur || prev === null || prev.page !== l.page;
    if (prev && cur) {
      const samePage = prev.page === l.page;
      const gap = prev.y - l.y;
      if (samePage && (gap > prev.h * 1.75 || gap < 0)) newPara = true;
      else if (!samePage) {
        // a new page: the paragraph goes on when the line before did not end its sentence
        newPara = (/[.!?:…"”)]$/.test(prev.text) && prev.right < left + width * 0.85) || markPages.has(l.page);
      } else newPara = false;
      if (l.x > left + bodyH * 1.2 && l.x < left + width * 0.3 && !isHeading) newPara = true;
      if (prev.right < left + width * 0.75 && /[.!?:…"”)]$/.test(prev.text)) newPara = true;
      if (bullet) newPara = true;
      // the first word of a paragraph alone on a line (a drop cap: "Once" / "upon a time…") → join it again
      const c0 = cur as PB;
      if (samePage && c0.k === "p" && c0.s[0].t === prev.text && prev.text.length <= 12 && !/[.!?:…"”»),;-]$/.test(prev.text) && !isHeading && !bullet) newPara = false;
      const curHeading: boolean = (cur as PB).k === "h";
      if (curHeading !== isHeading) newPara = true;
      if (curHeading && isHeading && Math.abs((cur as PB).size - l.h) > 0.5) newPara = true;
    }
    if (newPara) {
      flush();
      cur = {
        k: isHeading ? "h" : bullet ? "li" : "p",
        l: isHeading ? (l.h > bodyH * 1.6 ? 1 : l.h > bodyH * 1.35 ? 2 : 3) : undefined,
        s: [{ t: bullet ? l.text.replace(BULLET, "") : l.text }],
        page: l.page,
        size: l.h,
      };
    } else if (cur) {
      const t = cur.s[0].t;
      if (/[A-Za-zÀ-ỹ]-$/.test(t) && /^[a-zà-ỹ]/.test(l.text)) cur.s[0].t = t.slice(0, -1) + l.text;
      else cur.s[0].t = t + " " + l.text;
    }
    prev = l;
  }
  flush();

  // 4. Chapters: by the outline of the PDF, else by large headings, else by groups of pages
  let chapters: Chapter[] = [];
  if (marks.length >= 2) {
    // the pages before the first chapter (cover, copyright, dedication) become "Front matter"
    const front = blocks.filter((b) => b.page < marks[0].page);
    if (front.length) chapters.push({ title: tr("Front matter", "Mở đầu"), blocks: front.map(strip) });
    for (let i = 0; i < marks.length; i++) {
      const from = marks[i].page;
      const to = i + 1 < marks.length ? marks[i + 1].page : Infinity;
      const bs = blocks.filter((b) => b.page >= from && b.page < to);
      // an outline with only numbers ("1", "2"…) shows as "Chapter 1"
      const title = /^\d{1,4}$/.test(marks[i].title) ? tr("Chapter {n}", "Chương {n}", { n: marks[i].title }) : marks[i].title;
      if (bs.length) chapters.push({ title, blocks: bs.map(strip) });
    }
  }
  if (chapters.length < 2) {
    // the largest heading level with a sensible count (3–400) marks the chapters
    const level = [1, 2, 3].find((lv) => {
      const k = blocks.filter((b) => b.k === "h" && b.l === lv).length;
      return k >= 3 && k <= 400;
    });
    if (level) {
      chapters = [];
      let c: Chapter = { title: tr("Front matter", "Mở đầu"), blocks: [] };
      for (const b of blocks) {
        if (b.k === "h" && b.l === level) {
          if (c.blocks.length) chapters.push(c);
          c = { title: b.s[0].t.slice(0, 100), blocks: [] };
        }
        c.blocks.push(strip(b));
      }
      if (c.blocks.length) chapters.push(c);
    } else {
      chapters = [];
      const step = 10;
      for (let p = 1; p <= n; p += step) {
        const bs = blocks.filter((b) => b.page >= p && b.page < p + step);
        if (bs.length) chapters.push({ title: tr("Pages {a}–{b}", "Trang {a}–{b}", { a: p, b: Math.min(n, p + step - 1) }), blocks: bs.map(strip) });
      }
    }
  }

  let title = "";
  let author = "";
  try {
    const meta: any = await doc.getMetadata();
    title = (meta?.info?.Title ?? "").trim();
    author = (meta?.info?.Author ?? "").trim();
  } catch {
    /* the file name will do */
  }
  if (!title || /^untitled|microsoft word/i.test(title)) {
    title = path.split(/[\\/]/).pop()!.replace(/\.pdf$/i, "");
  }
  await task.destroy();
  return { id: "", title, author, format: "pdf", path, chapters };
}

function strip(b: Block & { page?: number; size?: number }): Block {
  return b.l ? { k: b.k, l: b.l, s: b.s } : { k: b.k, s: b.s };
}

async function outlineMarks(doc: pdfjs.PDFDocumentProxy): Promise<{ title: string; page: number }[]> {
  try {
    const outline = await doc.getOutline();
    if (!outline?.length) return [];
    let items = outline;
    // an outline with 1–2 root items (the title of the book): take their children
    if (items.length <= 2 && items.some((i) => i.items?.length)) items = items.flatMap((i) => i.items ?? []);
    const out: { title: string; page: number }[] = [];
    for (const it of items) {
      try {
        let dest: any = it.dest;
        if (typeof dest === "string") dest = await doc.getDestination(dest);
        if (!Array.isArray(dest)) continue;
        const ref = dest[0];
        const idx = typeof ref === "number" ? ref : await doc.getPageIndex(ref);
        out.push({ title: (it.title || "").trim() || tr("Page {n}", "Trang {n}", { n: idx + 1 }), page: idx + 1 });
      } catch {
        /* leave out a broken item */
      }
    }
    out.sort((a, b) => a.page - b.page);
    return out.filter((m, i) => i === 0 || m.page !== out[i - 1].page);
  } catch {
    return [];
  }
}
