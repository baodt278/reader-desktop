import assert from "node:assert/strict";
import { test } from "node:test";
import { setLang, tr } from "../src/i18n.ts";

test("a text comes in the chosen language, with its places filled in", () => {
  Object.assign(globalThis, { document: { documentElement: { lang: "" } } });
  assert.equal(tr("Close", "Đóng"), "Close");
  assert.equal(tr("Page {n} of {all}", "Trang {n}/{all}", { n: 2, all: 9 }), "Page 2 of 9");
  setLang("vi");
  assert.equal(document.documentElement.lang, "vi");
  assert.equal(tr("Page {n} of {all}", "Trang {n}/{all}", { n: 2, all: 9 }), "Trang 2/9");
  assert.equal(tr("Keep {braces}", "Giữ {braces}"), "Giữ {braces}");
});
