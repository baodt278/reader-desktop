import "@fontsource-variable/inter";
import "@fontsource-variable/literata";
import "@fontsource-variable/nunito-sans";
import "@fontsource/be-vietnam-pro/400.css";
import "@fontsource/be-vietnam-pro/500.css";
import "@fontsource/be-vietnam-pro/600.css";
import "@fontsource/be-vietnam-pro/700.css";
import "./styles.css";
import "./devmock";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { api } from "./api";
import { buildShell, el, setIcon } from "./dom";
import { BOOK_EXTS, BOOK_EXT_RE, countBook, isBook, NO_WORDS, readShare, searchBook, type Hit } from "./text";
import type { Block, Book, DirNode, LibEntry, Progress, Settings, Span, Theme, UpdateInfo } from "./types";
import { getLang, setLang, systemLang, tr, type Lang } from "./i18n";
import { isMac, KEY } from "./platform";

const DEFAULTS: Settings = {
  folder: "",
  fontSize: 17,
  lineHeight: 1.7,
  width: 720,
  font: "Nunito Sans Variable",
  uiFont: "Nunito Sans Variable",
  align: "left",
  scroll: "chapter",
  autoUpdate: true,
  lang: "vi",
  lastUpdateCheck: 0,
  theme: "auto",
  sidebar: true,
  toc: false,
  expanded: [],
};

const st = {
  settings: { ...DEFAULTS } as Settings,
  lib: [] as LibEntry[],
  tree: null as DirNode | null,
  book: null as Book | null,
  words: NO_WORDS,
  pos: { chapter: 0, block: 0 } as Progress,
  loading: false,
  panel: "toc" as "toc" | "search",
};

const win = getCurrentWindow();
const $ = <T extends HTMLElement = HTMLElement>(sel: string) => document.querySelector(sel) as T;

// =============================================================== content

function appendSpans(parent: HTMLElement, spans: Span[]) {
  for (const s of spans) {
    let target: HTMLElement = parent;
    if (s.b) target = target.appendChild(el("strong"));
    if (s.i) target = target.appendChild(el("em"));
    s.t.split("\n").forEach((p, idx) => {
      if (idx > 0) target.append(el("br"));
      if (p) target.append(document.createTextNode(p));
    });
  }
}

/** Each block has data-i = its index in the chapter, to save and restore the reading position. */
function renderBlocks(blocks: Block[]): DocumentFragment {
  const frag = document.createDocumentFragment();
  let list: HTMLElement | null = null;
  let quote: HTMLElement | null = null;
  blocks.forEach((b, i) => {
    if (b.k !== "li") list = null;
    if (b.k !== "q") quote = null;
    let e: HTMLElement;
    if (b.k === "h") {
      e = el(`h${Math.min(4, Math.max(1, b.l ?? 2))}` as "h2");
      frag.append(e);
    } else if (b.k === "li") {
      if (!list) {
        list = el(b.l ? "ol" : "ul");
        if (b.l) (list as HTMLOListElement).start = b.l;
        frag.append(list);
      }
      e = list.appendChild(el("li"));
    } else if (b.k === "q") {
      if (!quote) quote = frag.appendChild(el("blockquote"));
      e = quote.appendChild(el("p"));
    } else {
      e = frag.appendChild(el(b.k === "pre" ? "pre" : "p"));
    }
    e.dataset.i = String(i);
    appendSpans(e, b.s);
  });
  return frag;
}

// =============================================================== book & reading position

const chapters = () => st.book?.chapters ?? [];

let saveTimer = 0;
function saveProgress() {
  if (!st.book) return;
  clearTimeout(saveTimer);
  const id = st.book.id;
  const p: Progress = { ...st.pos, pct: readShare(st.words, st.pos) };
  const e = st.lib.find((x) => x.id === id);
  if (e) e.progress = p;
  saveTimer = window.setTimeout(() => {
    api.setProgress(id, p).catch(() => {});
    renderRecent();
    renderTree();
  }, 500);
}

let settingsTimer = 0;
function saveSettings() {
  clearTimeout(settingsTimer);
  settingsTimer = window.setTimeout(() => api.saveSettings(st.settings).catch((e) => toast(String(e))), 300);
}

async function openPath(path: string, reparse = false) {
  if (st.loading) return;
  const lower = path.toLowerCase();
  if (!isBook(lower)) return toast(tr("Only EPUB, PDF, FB2, MOBI, TXT and RTF files can be opened", "Chỉ mở được EPUB, PDF, FB2, MOBI, TXT và RTF"));
  if (!reparse && st.book?.path === path) return;
  st.loading = true;
  try {
    let book: Book | null = null;
    if (!reparse) {
      const id = await api.findBook(path);
      if (id) book = await api.loadBook(id).catch(() => null);
    }
    if (!book) {
      showLoading(tr("Opening…", "Đang mở…"));
      if (!lower.endsWith(".pdf")) {
        book = await api.importBook(path);
      } else {
        const { parsePdf } = await import("./pdf");
        const data = await api.readFile(path);
        const parsed = await parsePdf(data, path, (d, t) => showLoading(tr("Reading PDF… page {d}/{n}", "Đang đọc PDF… {d}/{n} trang", { d, n: t })));
        book = await api.saveBook(parsed);
      }
    }
    st.lib = await api.library();
    setBook(book);
  } catch (e) {
    toast(String(e instanceof Error ? e.message : e));
    renderContent();
  } finally {
    st.loading = false;
  }
}

async function openEntry(id: string) {
  try {
    const book = await api.loadBook(id);
    st.lib = await api.library();
    setBook(book);
  } catch {
    // the stored copy is gone: read the original file again
    const e = st.lib.find((x) => x.id === id);
    if (e) openPath(e.path, true);
  }
}

function setBook(book: Book) {
  st.book = book;
  st.words = countBook(book.chapters);
  const p = st.lib.find((e) => e.id === book.id)?.progress;
  st.pos =
    p && typeof p === "object" && typeof p.chapter === "number"
      ? { chapter: Math.min(p.chapter, book.chapters.length - 1), block: p.block ?? 0 }
      : { chapter: 0, block: 0 };
  renderAll();
  restorePosition();
  saveProgress();
  $("#scroller").focus({ preventScroll: true });
}

async function openFileDialog() {
  const path = await open({
    multiple: false,
    defaultPath: st.settings.folder || undefined,
    filters: [{ name: tr("Books", "Sách"), extensions: BOOK_EXTS.flatMap((e) => [e, e.toUpperCase()]) }],
  });
  if (typeof path === "string") openPath(path);
}

async function openFolderDialog() {
  const path = await open({ directory: true, multiple: false, defaultPath: st.settings.folder || undefined });
  if (typeof path === "string") {
    st.settings.folder = path;
    saveSettings();
    await loadTree();
  }
}

async function loadTree() {
  try {
    if (!st.settings.folder) st.settings.folder = await api.defaultDir();
    st.tree = await api.scanDir(st.settings.folder);
  } catch (e) {
    st.tree = null;
    toast(String(e));
  }
  renderTree();
  renderStatus();
}

// =============================================================== render

function renderAll() {
  applySettings();
  renderRecent();
  renderTree();
  renderContent();
  renderPanel();
  renderStatus();
}

function applySettings() {
  const s = st.settings;
  const r = document.documentElement.style;
  r.setProperty("--read-size", `${s.fontSize}px`);
  r.setProperty("--read-lh", String(s.lineHeight));
  r.setProperty("--read-w", `${s.width}px`);
  r.setProperty("--font", `${cssFamily(s.uiFont)}, "Nunito Sans Variable", system-ui, sans-serif`);
  r.setProperty("--read-font", `${cssFamily(s.font)}, "Nunito Sans Variable", serif`);
  r.setProperty("--read-align", s.align);
  document.documentElement.dataset.theme = s.theme;
  $("#app").classList.toggle("no-side", !s.sidebar);
  $("#app").classList.toggle("no-panel", !s.toc);
  setIcon($("#s-font"), "aa");
  $("#s-font").append(el("span", "", String(s.fontSize)));
}

function percent(p: Progress | null | undefined) {
  return p && typeof p.pct === "number" ? `${Math.round(p.pct * 100)}%` : "";
}

function renderRecent() {
  const box = $("#recent");
  box.textContent = "";
  const items = st.lib.slice(0, 6);
  $("#recent-wrap").hidden = items.length === 0;
  for (const e of items) {
    const b = el("button", "sess flat" + (e.id === st.book?.id ? " cur" : ""));
    b.title = e.path;
    b.append(el("span", "name", e.title), el("span", "pct", percent(e.progress)));
    const x = el("span", "act");
    setIcon(x, "close");
    x.title = tr("Remove from list", "Bỏ khỏi danh sách");
    x.onclick = async (ev) => {
      ev.stopPropagation();
      await api.removeBook(e.id);
      st.lib = await api.library();
      renderRecent();
      renderTree();
    };
    b.append(x);
    b.onclick = () => openEntry(e.id);
    box.append(b);
  }
}

function renderTree() {
  const box = $("#tree");
  box.textContent = "";
  const t = st.tree;
  $("#folder-name").textContent = t ? t.name : tr("No folder selected", "Chưa chọn thư mục");
  $("#folder-path").textContent = st.settings.folder.replace(/^(\/home\/[^/]+|\/Users\/[^/]+|[A-Za-z]:\\Users\\[^\\]+)/, "~");
  if (!t) return;
  if (!t.dirs.length && !t.files.length) {
    box.append(el("div", "empty", tr("No books in this folder.", "Không có file sách nào trong thư mục này.")));
    return;
  }
  const progressByPath = new Map(st.lib.map((e) => [e.path, e.progress]));
  const expanded = new Set(st.settings.expanded);
  const walk = (node: DirNode, depth: number) => {
    for (const d of node.dirs) {
      const isOpen = expanded.has(d.path);
      const b = el("button", "tree-dir" + (isOpen ? " open" : ""));
      b.style.paddingLeft = `${10 + depth * 16}px`;
      const chev = el("span", "chev");
      setIcon(chev, "chevronRight");
      b.append(chev, el("span", "name", d.name));
      b.onclick = () => {
        if (expanded.has(d.path)) expanded.delete(d.path);
        else expanded.add(d.path);
        st.settings.expanded = [...expanded];
        saveSettings();
        renderTree();
      };
      box.append(b);
      if (isOpen) walk(d, depth + 1);
    }
    for (const f of node.files) {
      const b = el("button", "sess flat tree-file" + (f.path === st.book?.path ? " cur" : ""));
      b.style.paddingLeft = `${10 + depth * 16 + (depth ? 4 : 0)}px`;
      b.title = f.name;
      const ic = el("span", "fic");
      setIcon(ic, "file");
      const name = f.name.replace(BOOK_EXT_RE, "");
      const ext = (BOOK_EXT_RE.exec(f.name)?.[1] ?? "").replace(/\.zip$/i, "");
      b.append(ic, el("span", "name", name), el("span", "ext", ext), el("span", "pct", percent(progressByPath.get(f.path))));
      b.onclick = () => openPath(f.path);
      box.append(b);
    }
  };
  walk(t, 0);
}

function renderContent() {
  const c = $("#content");
  c.textContent = "";
  if (!st.book) {
    const w = el("div", "welcome");
    w.append(el("h1", "", "Reader"));
    w.append(el("p", "", tr("Pick a book on the left, open a file with {k}+O, or drop a book here.", "Chọn một cuốn sách ở cột bên trái, mở file bằng {k}+O, hoặc kéo thả file sách vào đây.", { k: KEY })));
    if (st.lib[0]) {
      const e = st.lib[0];
      const b = el("button", "resume");
      b.append(el("span", "", tr("Continue: ", "Đọc tiếp: ")), el("strong", "", e.title), el("span", "dim", `  ${percent(e.progress)}`));
      b.onclick = () => openEntry(e.id);
      w.append(b);
    }
    c.append(w);
    $("#title").textContent = "Reader";
    return;
  }
  // continuous: build only the current chapter, those before and after are added while scrolling (fillChapters)
  const ci = st.pos.chapter;
  loaded = { from: ci, to: ci };
  c.append(chapterSection(ci));
  if (continuous()) {
    const end = el("div", "book-end dim", tr("The end", "Hết sách"));
    end.id = "book-end";
    c.append(end);
    syncBookEnd();
  } else c.append(chapterNav(ci));
  updateTitle();
}

const continuous = () => st.settings.scroll === "continuous";

/** Previous / next chapter buttons at the end of a chapter (one chapter at a time). */
function chapterNav(ci: number): HTMLElement {
  const nav = el("div", "chapter-nav");
  if (ci > 0) {
    const prev = el("button", "nav-btn");
    prev.append(el("span", "dim", tr("← Previous chapter", "← Chương trước")), el("span", "", chapters()[ci - 1].title));
    prev.onclick = () => gotoChapter(ci - 1);
    nav.append(prev);
  } else nav.append(el("span"));
  if (ci + 1 < chapters().length) {
    const next = el("button", "nav-btn right");
    next.append(el("span", "dim", tr("Next chapter →", "Chương sau →")), el("span", "", chapters()[ci + 1].title));
    next.onclick = () => gotoChapter(ci + 1);
    nav.append(next);
  } else nav.append(el("span", "end dim", tr("The end", "Hết sách")));
  return nav;
}

/** A chapter in the reading area: <section data-ch>, the blocks in it have data-i. */
function chapterSection(ci: number): HTMLElement {
  const ch = chapters()[ci];
  const sec = el("section", "chap");
  sec.dataset.ch = String(ci);
  // a chapter without a heading of its own (common in PDF) gets its title, so that one sees where it starts
  if (ch.blocks[0]?.k !== "h") sec.append(el("div", "chap-title", ch.title));
  const art = el("article", "article");
  art.append(renderBlocks(ch.blocks));
  sec.append(art);
  return sec;
}

function syncBookEnd() {
  const e = document.getElementById("book-end");
  if (e) e.hidden = loaded.to < chapters().length - 1;
}

function updateTitle() {
  if (!st.book) return;
  const ch = chapters()[st.pos.chapter];
  $("#title").textContent = "";
  $("#title").append(el("span", "", st.book.title), el("span", "dim", `  ·  ${ch.title}`));
  win.setTitle(`${ch.title} — ${st.book.title}`).catch(() => {});
}

function showLoading(text: string) {
  const c = $("#content");
  c.textContent = "";
  const w = el("div", "welcome");
  const th = el("div", "thinking");
  th.append(el("span", "spark"), el("span", "shimmer", text));
  w.append(th);
  c.append(w);
}

function renderStatus() {
  $("#s-folder").textContent = st.tree?.name ?? "";
  if (!st.book) {
    $("#s-chapter").textContent = tr("No book open", "Chưa mở sách");
    $("#s-meter").style.width = "0%";
    $("#s-pct").textContent = "";
    return;
  }
  // only the position: the name of a chapter (say "Chapter 19") may have another number when the book has front matter
  $("#s-chapter").textContent = `${st.pos.chapter + 1}/${chapters().length}`;
  $("#s-chapter").title = chapters()[st.pos.chapter]?.title ?? "";
  const p = Math.round(readShare(st.words, st.pos) * 100);
  $("#s-meter").style.width = `${p}%`;
  $("#s-pct").textContent = `${p}%`;
}

// ---- right panel: contents / search

let searchResults: Hit[] = [];
const MAX_RESULTS = 200;
let lastQuery = "";

function renderPanel() {
  $("#tab-toc").classList.toggle("on", st.panel === "toc");
  $("#tab-search").classList.toggle("on", st.panel === "search");
  const body = $("#panel-body");
  body.textContent = "";
  if (!st.book) {
    body.append(el("div", "empty", tr("No book open.", "Chưa mở sách.")));
    return;
  }
  if (st.panel === "toc") {
    chapters().forEach((ch, i) => {
      const b = el("button", "toc-item" + (i === st.pos.chapter ? " cur" : ""));
      b.append(el("span", "num", String(i + 1)), el("span", "name", ch.title));
      b.onclick = () => gotoChapter(i);
      body.append(b);
    });
    requestAnimationFrame(() => body.querySelector(".cur")?.scrollIntoView({ block: "center" }));
  } else {
    if (!lastQuery) {
      body.append(el("div", "empty", tr("Type in the search box below and press Enter. Accents are ignored.", "Gõ từ khóa vào ô tìm kiếm phía dưới rồi bấm Enter. Không phân biệt dấu.")));
      return;
    }
    const n = searchResults.length;
    body.append(el("div", "empty", n ? tr("{n} results for “{q}”", "{n} kết quả cho “{q}”", { n: `${n}${n >= MAX_RESULTS ? "+" : ""}`, q: lastQuery }) : tr("No results for “{q}”", "Không tìm thấy “{q}”", { q: lastQuery })));
    for (const h of searchResults) {
      const b = el("button", "hit");
      b.append(el("span", "where", chapters()[h.c].title), el("span", "snip", h.snip));
      b.onclick = () => gotoBlock(h.c, h.i, true);
      body.append(b);
    }
  }
}

function runSearch(q: string) {
  if (!st.book) return;
  lastQuery = q.trim();
  searchResults = searchBook(chapters(), lastQuery, MAX_RESULTS);
  st.panel = "search";
  setPanel(true);
}

function setPanel(on: boolean) {
  const keep = { ...st.pos };
  st.settings.toc = on;
  saveSettings();
  applySettings();
  renderPanel();
  if (st.book) requestAnimationFrame(() => scrollToBlock(keep.chapter, keep.block));
}

// =============================================================== moving around & scrolling

/** The chapters now in the reading area (one after another). */
let loaded = { from: 0, to: -1 };
const MAX_LOADED = 5;

function gotoChapter(c: number) {
  if (!st.book || c < 0 || c >= chapters().length) return;
  st.pos = { chapter: c, block: 0 };
  renderContent();
  renderPanel();
  renderStatus();
  ignoreScroll = true;
  $("#scroller").scrollTop = 0;
  fillChapters();
  requestAnimationFrame(() => (ignoreScroll = false));
  saveProgress();
}

function gotoBlock(c: number, i: number, flash = false) {
  if (!st.book) return;
  const changed = c !== st.pos.chapter;
  st.pos = { chapter: c, block: i };
  if (c < loaded.from || c > loaded.to) renderContent();
  else if (changed) updateTitle();
  if (changed) renderPanel();
  scrollToBlock(c, i, flash);
  renderStatus();
  saveProgress();
}

function sectionOf(c: number) {
  return document.querySelector<HTMLElement>(`#content .chap[data-ch="${c}"]`);
}

function scrollToBlock(c: number, i: number, flash = false) {
  const sc = $("#scroller");
  if (!sectionOf(c)) {
    if (!st.book) return;
    renderContent();
  }
  // two passes: the first may not reach a block near the end of a chapter (the next one is not there yet),
  // fillChapters adds it, then the second measures again and scrolls to the right place
  ignoreScroll = true;
  let e: HTMLElement | null | undefined = null;
  for (let pass = 0; pass < 2; pass++) {
    fillChapters();
    const sec = sectionOf(c);
    // the first block of a chapter: scroll to the first element of the chapter (its title, if any)
    e = i === 0 ? (sec?.firstElementChild as HTMLElement | null) : sec?.querySelector<HTMLElement>(`[data-i="${i}"]`);
    if (e) {
      const top = e.getBoundingClientRect().top - sc.getBoundingClientRect().top + sc.scrollTop;
      sc.scrollTop = Math.max(0, top - 24);
    } else sc.scrollTop = 0;
  }
  fillChapters();
  requestAnimationFrame(() => (ignoreScroll = false));
  if (flash && e && i !== 0) e.animate([{ backgroundColor: "var(--flash)" }, { backgroundColor: "transparent" }], { duration: 1800 });
}

/** Adds chapters before/after when scrolling near an edge and drops the far ones; what is being read stays in place. */
function fillChapters() {
  if (!st.book || !continuous()) return;
  const sc = $("#scroller");
  const c = $("#content");
  const end = document.getElementById("book-end");
  const n = chapters().length;
  const vh = sc.clientHeight || 600;
  for (let guard = 0; guard < 6 && loaded.to + 1 < n && sc.scrollHeight - sc.scrollTop - vh < vh * 1.5; guard++) {
    loaded.to++;
    c.insertBefore(chapterSection(loaded.to), end);
  }
  for (let guard = 0; guard < 6 && loaded.from > 0 && sc.scrollTop < vh; guard++) {
    loaded.from--;
    const before = sc.scrollHeight;
    c.insertBefore(chapterSection(loaded.from), c.firstChild);
    sc.scrollTop += sc.scrollHeight - before;
  }
  while (loaded.to - loaded.from + 1 > MAX_LOADED) {
    const cur = st.pos.chapter;
    if (cur - loaded.from > loaded.to - cur) {
      const before = sc.scrollHeight;
      sectionOf(loaded.from)?.remove();
      sc.scrollTop -= before - sc.scrollHeight;
      loaded.from++;
    } else {
      sectionOf(loaded.to)?.remove();
      loaded.to--;
    }
  }
  syncBookEnd();
}

function restorePosition() {
  // wait for the fonts: a font that changes after scrolling makes the text above longer and moves the place being read
  const pos = { ...st.pos };
  const go = () => requestAnimationFrame(() => scrollToBlock(pos.chapter, pos.block));
  document.fonts.ready.then(go, go);
}

/** Finds the first block visible at the top of the reading area (chapter + block index). */
function topPos(): Progress {
  const sc = $("#scroller");
  const items = document.querySelectorAll<HTMLElement>("#content [data-i]");
  if (!items.length) return { ...st.pos };
  const at = (e: HTMLElement): Progress => ({
    chapter: Number(e.closest<HTMLElement>("[data-ch]")?.dataset.ch ?? st.pos.chapter),
    block: Number(e.dataset.i),
  });
  // at the bottom of the last chapter: that is the last block of the book
  if ((loaded.to === chapters().length - 1 || !continuous()) && sc.scrollTop > 0 && sc.scrollTop + sc.clientHeight >= sc.scrollHeight - 4) {
    return at(items[items.length - 1]);
  }
  // scrollToBlock puts a block 24px below the top; the limit must be larger, or the block before it
  // (whose bottom is only a few px from the top) counts as the one being read and the position slips back at every start
  const limit = sc.getBoundingClientRect().top + 30;
  let lo = 0;
  let hi = items.length - 1;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (items[mid].getBoundingClientRect().bottom <= limit) lo = mid + 1;
    else hi = mid;
  }
  return at(items[lo]);
}

let scrollRaf = 0;
let ignoreScroll = false;
function onScroll() {
  if (!st.book || scrollRaf || ignoreScroll) return;
  scrollRaf = requestAnimationFrame(() => {
    scrollRaf = 0;
    fillChapters();
    const p = topPos();
    if (p.chapter !== st.pos.chapter) {
      st.pos = p;
      updateTitle();
      renderPanel();
      renderStatus();
      saveProgress();
    } else if (p.block !== st.pos.block) {
      st.pos.block = p.block;
      renderStatus();
      saveProgress();
    }
  });
}

/** Changes a text setting and keeps the paragraph being read. */
function changeSetting<K extends keyof Settings>(k: K, v: Settings[K]) {
  const keep = { ...st.pos };
  st.settings[k] = v;
  saveSettings();
  applySettings();
  renderAaPop();
  if (st.book && k === "scroll") renderContent();
  if (st.book) requestAnimationFrame(() => scrollToBlock(keep.chapter, keep.block));
}

// =============================================================== text settings

/** Fonts that come with the app (all have Vietnamese accents). */
const builtinFonts = (): [string, string][] => [
  ["Nunito Sans Variable", "Nunito Sans"],
  ["Be Vietnam Pro", "Be Vietnam Pro"],
  ["Inter Variable", "Inter"],
  ["Literata Variable", tr("Literata (serif)", "Literata (có chân)")],
];
let systemFonts: string[] = [];

const cssFamily = (f: string) => {
  const name = f.replace(/["\\]/g, "");
  return `"${name}"`;
};

function fontSelect(value: string, onChange: (v: string) => void): HTMLSelectElement {
  const sel = el("select", "font-sel");
  const g1 = el("optgroup");
  g1.label = tr("Bundled with Reader", "Có sẵn trong Reader");
  for (const [v, l] of builtinFonts()) {
    const o = el("option", "", l);
    o.value = v;
    o.style.fontFamily = cssFamily(v);
    g1.append(o);
  }
  sel.append(g1);
  if (systemFonts.length) {
    const g2 = el("optgroup");
    g2.label = tr("Installed on this computer", "Đã cài trên máy");
    for (const f of systemFonts) {
      const o = el("option", "", f);
      o.value = f;
      g2.append(o);
    }
    sel.append(g2);
  }
  if (![...sel.options].some((o) => o.value === value)) {
    const o = el("option", "", tr("{f} (not found)", "{f} (không tìm thấy)", { f: value }));
    o.value = value;
    sel.prepend(o);
  }
  sel.value = value;
  sel.style.fontFamily = cssFamily(value);
  sel.onchange = () => onChange(sel.value);
  return sel;
}

function renderAaPop() {
  const pop = $("#aa-pop");
  if (pop.hidden) return;
  const s = st.settings;
  pop.textContent = "";
  const row = (label: string, ...ctrls: HTMLElement[]) => {
    const r = el("div", "row");
    r.append(el("span", "lbl", label));
    const g = el("div", "ctrls");
    g.append(...ctrls);
    r.append(g);
    pop.append(r);
  };
  const btn = (text: string, fn: () => void, on = false, cls = "") => {
    const b = el("button", "seg" + (on ? " on" : "") + (cls ? " " + cls : ""), text);
    b.onclick = fn;
    return b;
  };
  const stepper = (val: string, dec: () => void, inc: () => void) => {
    const w = el("div", "stepper");
    w.append(btn("−", dec), el("span", "val", val), btn("+", inc));
    return w;
  };
  const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
  const lh = (d: number) => clamp(Math.round((s.lineHeight + d) * 10) / 10, 1.2, 2.4);
  row(tr("Font size", "Cỡ chữ"), stepper(`${s.fontSize}`, () => changeSetting("fontSize", clamp(s.fontSize - 1, 12, 32)), () => changeSetting("fontSize", clamp(s.fontSize + 1, 12, 32))));
  row(tr("Line height", "Giãn dòng"), stepper(s.lineHeight.toFixed(1), () => changeSetting("lineHeight", lh(-0.1)), () => changeSetting("lineHeight", lh(0.1))));
  row(tr("Width", "Độ rộng"), stepper(`${s.width}`, () => changeSetting("width", clamp(s.width - 40, 480, 1200)), () => changeSetting("width", clamp(s.width + 40, 480, 1200))));
  row(tr("Reading font", "Phông đọc"), fontSelect(s.font, (v) => changeSetting("font", v)));
  row(tr("Interface font", "Phông giao diện"), fontSelect(s.uiFont, (v) => changeSetting("uiFont", v)));
  row(
    tr("Chapters", "Chuyển chương"),
    btn(tr("One at a time", "Từng chương"), () => changeSetting("scroll", "chapter"), s.scroll === "chapter"),
    btn(tr("Continuous", "Cuộn liền"), () => changeSetting("scroll", "continuous"), s.scroll === "continuous"),
  );
  row(tr("Alignment", "Căn lề"), btn(tr("Left", "Trái"), () => changeSetting("align", "left"), s.align === "left"), btn(tr("Justified", "Đều hai bên"), () => changeSetting("align", "justify"), s.align === "justify"));
  const themes: [Theme, string][] = [["auto", tr("Auto", "Tự động")], ["light", tr("Light", "Sáng")], ["sepia", tr("Paper", "Giấy")], ["dark", tr("Dark", "Tối")]];
  row(tr("Theme", "Nền"), ...themes.map(([t, l]) => btn(l, () => changeSetting("theme", t), s.theme === t)));
  row(
    tr("Ngôn ngữ / Language", "Ngôn ngữ / Language"),
    btn("Tiếng Việt", () => switchLang("vi"), getLang() === "vi"),
    btn("English", () => switchLang("en"), getLang() === "en"),
  );
  row(
    appVersion ? tr("Updates · {v}", "Cập nhật · {v}", { v: appVersion }) : tr("Updates", "Cập nhật"),
    btn(tr("Auto-check", "Tự kiểm tra"), () => changeSetting("autoUpdate", !s.autoUpdate), s.autoUpdate),
    btn(tr("Check now", "Kiểm tra ngay"), () => checkUpdate(true)),
  );
  const reset = el("button", "reset", tr("Reset to defaults", "Khôi phục mặc định"));
  reset.onclick = () => {
    st.settings.lineHeight = DEFAULTS.lineHeight;
    st.settings.width = DEFAULTS.width;
    st.settings.font = DEFAULTS.font;
    st.settings.uiFont = DEFAULTS.uiFont;
    st.settings.align = DEFAULTS.align;
    st.settings.theme = DEFAULTS.theme;
    changeSetting("fontSize", DEFAULTS.fontSize);
  };
  pop.append(reset);
}

function toggleAa(anchor: HTMLElement) {
  const pop = $("#aa-pop");
  pop.hidden = !pop.hidden;
  if (pop.hidden) return;
  renderAaPop();
  const a = anchor.getBoundingClientRect();
  const r = pop.getBoundingClientRect();
  const top = a.bottom + 6 + r.height > innerHeight ? a.top - r.height - 6 : a.bottom + 6;
  pop.style.top = `${Math.max(8, top)}px`;
  pop.style.left = `${Math.max(8, Math.min(innerWidth - r.width - 8, a.right - r.width))}px`;
}

// =============================================================== small helpers

let toastTimer = 0;
function toast(msg: string) {
  const t = $("#toast");
  t.textContent = msg;
  t.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => t.classList.remove("show"), 2800);
}

async function syncMaxIcon() {
  try {
    setIcon($("#w-max"), (await win.isMaximized()) ? "restore" : "max");
  } catch {
    /* only the icon would be wrong */
  }
}

async function toggleFullscreen() {
  try {
    await win.setFullscreen(!(await win.isFullscreen()));
  } catch (e) {
    toast(String(e));
  }
}

function toggleSidebar() {
  const keep = { ...st.pos };
  st.settings.sidebar = !st.settings.sidebar;
  saveSettings();
  applySettings();
  if (st.book) requestAnimationFrame(() => scrollToBlock(keep.chapter, keep.block));
}

function toggleToc() {
  if (st.settings.toc && st.panel === "toc") return setPanel(false);
  st.panel = "toc";
  setPanel(true);
}

function bind() {
  const on = (id: string, fn: (e: MouseEvent) => void) => ($(id).onclick = fn);
  on("#n-file", openFileDialog);
  on("#n-folder", openFolderDialog);
  on("#n-search", () => $("#search").focus());
  on("#n-toc", toggleToc);
  on("#b-toc", toggleToc);
  on("#b-panel", toggleSidebar);
  on("#b-side-open", toggleSidebar);
  on("#b-back", () => gotoChapter(st.pos.chapter - 1));
  on("#b-fwd", () => gotoChapter(st.pos.chapter + 1));
  on("#b-refresh", () => loadTree().then(() => toast(tr("Folder rescanned", "Đã quét lại thư mục"))));
  on("#b-aa", (e) => {
    e.stopPropagation();
    toggleAa($("#b-aa"));
  });
  on("#s-font", (e) => {
    e.stopPropagation();
    toggleAa($("#s-font"));
  });
  on("#tab-toc", () => {
    st.panel = "toc";
    renderPanel();
  });
  on("#tab-search", () => {
    st.panel = "search";
    renderPanel();
  });
  on("#p-close", () => setPanel(false));
  on("#w-full", toggleFullscreen);
  on("#w-min", () => win.minimize());
  on("#w-max", () => win.toggleMaximize());
  on("#w-close", () => win.close());

  $("#aa-pop").onclick = (e) => e.stopPropagation();
  document.addEventListener("click", () => {
    $("#aa-pop").hidden = true;
  });

  const search = $("#search") as HTMLInputElement;
  search.addEventListener("keydown", (e) => {
    if (e.key === "Enter") runSearch(search.value);
    if (e.key === "Escape") {
      search.blur();
      $("#scroller").focus({ preventScroll: true });
    }
    e.stopPropagation();
  });

  $("#scroller").addEventListener("scroll", onScroll, { passive: true });

  document.addEventListener("keydown", (e) => {
    const mod = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    if (e.key === "Escape") {
      if (!$("#aa-pop").hidden) $("#aa-pop").hidden = true;
      else if (st.settings.toc) setPanel(false);
      return;
    }
    if (mod && k === "o") {
      e.preventDefault();
      openFileDialog();
    } else if (mod && k === "f") {
      e.preventDefault();
      search.focus();
      search.select();
    } else if (mod && k === "b") {
      e.preventDefault();
      toggleSidebar();
    } else if (mod && (e.key === "=" || e.key === "+")) {
      e.preventDefault();
      changeSetting("fontSize", Math.min(32, st.settings.fontSize + 1));
    } else if (mod && e.key === "-") {
      e.preventDefault();
      changeSetting("fontSize", Math.max(12, st.settings.fontSize - 1));
    } else if (mod && e.key === "0") {
      e.preventDefault();
      changeSetting("fontSize", DEFAULTS.fontSize);
    } else if (e.key === "F11") {
      e.preventDefault();
      toggleFullscreen();
    } else if (!mod && !e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      gotoChapter(st.pos.chapter - 1);
    } else if (!mod && !e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      gotoChapter(st.pos.chapter + 1);
    } else if (!mod && k === "t") {
      toggleToc();
    } else if (["PageDown", "PageUp", " ", "ArrowDown", "ArrowUp", "Home", "End"].includes(e.key)) {
      // scrolling keys go to the reading area wherever the focus is
      const sc = $("#scroller");
      if (document.activeElement !== sc) sc.focus({ preventScroll: true });
    }
  });

  // closing the window: write the reading position now, not when the timer ends
  win.onCloseRequested(async () => {
    clearTimeout(saveTimer);
    clearTimeout(settingsTimer);
    if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: readShare(st.words, st.pos) }).catch(() => {});
    await api.saveSettings(st.settings).catch(() => {});
  });

  win.onResized(() => syncMaxIcon());
  syncMaxIcon();

  getCurrentWebview().onDragDropEvent((ev) => {
    const p = ev.payload;
    if (p.type === "enter" || p.type === "over") $("#drop").hidden = false;
    else if (p.type === "leave") $("#drop").hidden = true;
    else if (p.type === "drop") {
      $("#drop").hidden = true;
      if (p.paths[0]) openPath(p.paths[0]);
    }
  });
}

// =============================================================== start

async function init() {
  let saved: Partial<Settings> = {};
  try {
    saved = await api.getSettings();
  } catch (e) {
    console.error(e);
  }
  // people from before (settings saved, but no lang) keep Vietnamese; a first start follows the system language
  const lang: Lang = saved.lang === "en" || saved.lang === "vi" ? saved.lang : Object.keys(saved).length ? "vi" : systemLang();
  setLang(lang);
  api.setLang(lang).catch(() => {});
  if (isMac) document.documentElement.classList.add("mac");
  buildShell($("#app"));
  try {
    st.settings = { ...DEFAULTS, ...saved, lang };
    // old settings hold "serif"/"sans"
    if (st.settings.font === "serif") st.settings.font = DEFAULTS.font;
    if (st.settings.font === "sans") st.settings.font = DEFAULTS.uiFont;
    st.lib = await api.library();
  } catch (e) {
    console.error(e);
  }
  bind();
  // in case the window manager ignored "maximized" when the window was made
  win.isMaximized().then((m) => (m ? undefined : win.maximize())).catch(() => {});
  renderAll();
  api.listFonts().then((f) => (systemFonts = f)).catch(() => {});
  await loadTree();
  api.appVersion().then((v) => (appVersion = v)).catch(() => {});
  // reopen the book read last, where it was left
  if (st.lib[0]) await openEntry(st.lib[0].id);
  // look for a new version once the book is open, at most once a day
  if (st.settings.autoUpdate && Date.now() - (st.settings.lastUpdateCheck || 0) > 24 * 3600 * 1000) {
    setTimeout(() => checkUpdate(false), 3000);
  }
}

/** Changes the language: saves the reading position and the settings, then reloads the page. */
async function switchLang(l: Lang) {
  if (l === getLang()) return;
  st.settings.lang = l;
  clearTimeout(saveTimer);
  clearTimeout(settingsTimer);
  if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: readShare(st.words, st.pos) }).catch(() => {});
  await api.saveSettings(st.settings).catch(() => {});
  location.reload();
}

// =============================================================== updates

let appVersion = "";
let updating = false;

/** manual: "Check now" was pressed → also say when there is nothing new or no network. */
async function checkUpdate(manual: boolean) {
  if (updating) return;
  if (manual) toast(tr("Checking for updates…", "Đang kiểm tra bản mới…"));
  try {
    const info = await api.checkUpdate();
    st.settings.lastUpdateCheck = Date.now();
    saveSettings();
    if (info) showUpdate(info);
    else if (manual) toast(`${tr("You're on the latest version", "Đang dùng bản mới nhất")}${appVersion ? ` (${appVersion})` : ""}`);
  } catch (e) {
    if (manual) toast(String(e));
  }
}

function showUpdate(info: UpdateInfo) {
  const box = $("#update");
  box.textContent = "";
  box.hidden = false;
  const head = el("div", "up-head");
  head.append(el("span", "spark"), el("strong", "", tr("Version {v} is available", "Có bản mới {v}", { v: info.version })));
  const sub = el("div", "up-sub dim", `${tr("Current {v}", "Đang dùng {v}", { v: info.current })}${info.size ? ` · ${(info.size / 1048576).toFixed(1)} MB` : ""}`);
  sub.title = info.notes;
  const actions = el("div", "up-actions");
  const later = el("button", "seg", tr("Later", "Để sau"));
  later.onclick = () => (box.hidden = true);
  const go = el("button", "seg on", tr("Update", "Cập nhật ngay"));
  go.onclick = () => runUpdate(info);
  actions.append(later, go);
  box.append(head, sub, actions);
}

async function runUpdate(info: UpdateInfo) {
  if (updating) return;
  updating = true;
  const box = $("#update");
  box.textContent = "";
  const th = el("div", "thinking");
  th.append(el("span", "spark"), el("span", "shimmer", tr("Downloading and installing {v}…", "Đang tải và cài {v}…", { v: info.version })));
  const hint = isMac
    ? tr("The .dmg will open in Finder.", "File .dmg sẽ mở ra trong Finder.")
    : /Windows/i.test(navigator.userAgent)
      ? tr("The installer will open and Reader will close.", "Bộ cài sẽ mở ra, Reader sẽ tự đóng.")
      : tr("You'll be asked for your password.", "Ubuntu sẽ hỏi mật khẩu để cài.");
  box.append(th, el("div", "up-sub dim", hint));
  try {
    const r = await api.applyUpdate();
    // write the reading position before the app reopens or quits
    clearTimeout(saveTimer);
    if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: readShare(st.words, st.pos) }).catch(() => {});
    await api.saveSettings(st.settings).catch(() => {});
    if (r.mode === "launched") {
      // Windows: the installer is open, quit so that it can replace the files
      setTimeout(() => api.exitApp(), 600);
      return;
    }
    box.textContent = "";
    const head = el("div", "up-head");
    const actions = el("div", "up-actions");
    if (r.mode === "opened") {
      head.append(el("strong", "", tr("Opened installer for {v}", "Đã mở file cài {v}", { v: r.version })));
      box.append(head, el("div", "up-sub dim", tr("Quit Reader, drag Reader into Applications (replace the old one), then open it again.", "Thoát Reader, kéo Reader vào Applications (thay bản cũ) rồi mở lại.")));
      const quit = el("button", "seg on", tr("Quit Reader", "Thoát Reader"));
      quit.onclick = () => api.exitApp();
      actions.append(quit);
    } else {
      head.append(el("strong", "", tr("Version {v} installed", "Đã cài bản {v}", { v: r.version })));
      box.append(head);
      const restart = el("button", "seg on", tr("Restart to use it", "Mở lại để dùng bản mới"));
      restart.onclick = () => api.restartApp();
      actions.append(restart);
    }
    box.append(actions);
  } catch (e) {
    toast(String(e));
    showUpdate(info);
  } finally {
    updating = false;
  }
}

init();

if (import.meta.env.DEV) (window as any).__open = openPath;
