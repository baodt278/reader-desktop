import type { Block } from "./types";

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

/** Bỏ dấu tiếng Việt để tìm kiếm không phân biệt dấu. */
export const fold = (s: string) =>
  s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D").toLowerCase();
