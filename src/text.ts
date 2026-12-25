import type { Block, Chapter, Progress } from "./types";

export const blockText = (b: Block) => b.s.map((s) => s.t).join("");

export function countWords(s: string): number {
  let n = 0;
  let inWord = false;
  for (const ch of s) {
    const ws = ch === " " || ch === "\n" || ch === "\t";
    if (!ws && !inWord) n++;
    inWord = !ws;
  }
  return n;
}

/** Takes the accents off, so that a search finds words typed without them. */
export const fold = (s: string) =>
  s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();

// "fb2.zip" is only for the folder tree; the open dialog filters by the last ending, and "zip" there would be too wide
export const BOOK_EXTS = ["epub", "pdf", "fb2", "fbz", "mobi", "prc", "azw", "txt", "rtf"];
export const BOOK_EXT_RE = /\.(epub|pdf|fb2\.zip|fb2|fbz|mobi|prc|azw|txt|rtf)$/i;
export const isBook = (p: string) => BOOK_EXT_RE.test(p);

/** How many words come before each place of a book. */
export interface WordCount {
  /** words before each block, by chapter; one more at the end: all words of the chapter */
  beforeBlock: number[][];
  beforeChapter: number[];
  total: number;
}
export const NO_WORDS: WordCount = { beforeBlock: [], beforeChapter: [], total: 1 };

export function countBook(chapters: Chapter[]): WordCount {
  const beforeBlock: number[][] = [];
  const beforeChapter: number[] = [];
  let total = 0;
  for (const ch of chapters) {
    beforeChapter.push(total);
    const before: number[] = [];
    let words = 0;
    for (const b of ch.blocks) {
      before.push(words);
      words += countWords(blockText(b));
    }
    before.push(words);
    beforeBlock.push(before);
    total += words;
  }
  return { beforeBlock, beforeChapter, total: Math.max(1, total) };
}

/** The share of the book that was read, 0 to 1. */
export function readShare(words: WordCount, p: Progress): number {
  const c = Math.min(p.chapter, words.beforeBlock.length - 1);
  if (c < 0) return 0;
  const before = words.beforeBlock[c];
  // at the last block of a chapter the whole chapter counts as read
  const atEnd = p.block >= before.length - 2;
  const within = atEnd ? before[before.length - 1] : before[Math.min(p.block, before.length - 1)];
  return (words.beforeChapter[c] + within) / words.total;
}

/** A search result: chapter, block, and the text around it. */
export interface Hit { c: number; i: number; snip: string }

/** The first match in each block, at most `max`. */
export function searchBook(chapters: Chapter[], query: string, max: number): Hit[] {
  const hits: Hit[] = [];
  if (!query) return hits;
  const wanted = fold(query);
  for (let c = 0; c < chapters.length; c++) {
    const blocks = chapters[c].blocks;
    for (let i = 0; i < blocks.length; i++) {
      const text = blockText(blocks[i]).normalize("NFC");
      const at = fold(text).indexOf(wanted);
      if (at < 0) continue;
      const from = Math.max(0, at - 50);
      hits.push({ c, i, snip: (from > 0 ? "…" : "") + text.slice(from, at + wanted.length + 80) + "…" });
      if (hits.length >= max) return hits;
    }
  }
  return hits;
}
