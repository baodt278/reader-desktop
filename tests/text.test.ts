import assert from "node:assert/strict";
import { test } from "node:test";
import { countBook, countWords, fold, isBook, NO_WORDS, readShare, searchBook } from "../src/text.ts";
import type { Chapter } from "../src/types.ts";

const chapter = (title: string, ...texts: string[]): Chapter => ({ title, blocks: texts.map((t) => ({ k: "p", s: [{ t }] })) });
const book = [chapter("1", "một hai", "ba bốn"), chapter("2", "năm sáu bảy", "tám", "chín mười")];

test("words are counted across spaces and line breaks", () => {
  assert.equal(countWords("  one two\nthree\t"), 3);
  assert.equal(countWords(""), 0);
});

test("the share that was read grows from 0 to 1", () => {
  const words = countBook(book);
  assert.equal(words.total, 10);
  assert.equal(readShare(words, { chapter: 1, block: 0 }), 0.4);
  assert.equal(readShare(words, { chapter: 1, block: 1 }), 0.7);
  assert.equal(readShare(words, { chapter: 1, block: 2 }), 1);
  assert.equal(readShare(words, { chapter: 9, block: 99 }), 1);
  assert.equal(readShare(NO_WORDS, { chapter: 0, block: 0 }), 0);
});

test("a search ignores accents and letter case, in either way of writing accents", () => {
  assert.equal(fold("Đường ĐỜI"), "duong doi");
  assert.deepEqual(searchBook(book, "BAY", 9), [{ c: 1, i: 0, snip: "năm sáu bảy…" }]);
  assert.equal(searchBook([chapter("1", "bảy".normalize("NFD"))], "bảy", 9).length, 1);
  assert.equal(searchBook(book, "m", 2).length, 2);
  assert.deepEqual(searchBook(book, "", 9), []);
});

test("a long paragraph shows only the part around the match", () => {
  const [hit] = searchBook([chapter("1", `${"a".repeat(80)} here ${"b".repeat(200)}`)], "here", 9);
  assert.equal(hit.snip, `…${"a".repeat(49)} here ${"b".repeat(79)}…`);
});

test("only book files open", () => {
  for (const name of ["a.epub", "A.PDF", "a.fb2.zip", "a.fbz", "a.prc", "a.azw"]) assert.equal(isBook(name), true, name);
  for (const name of ["a.zip", "a.docx", "pdf", "a.pdf.exe"]) assert.equal(isBook(name), false, name);
});
