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
import { icons } from "./icons";
import { blockText, countWords, fold } from "./text";
import type { Block, Book, DirNode, LibEntry, Progress, Settings, Span, Theme, UpdateInfo } from "./types";
import { getLang, setLang, systemLang, tr, type Lang } from "./i18n";

// macOS: phím ⌘ và nút cửa sổ gốc (đèn giao thông) thay cho nút tự vẽ
const isMac = /Mac/i.test(navigator.userAgent);
const KEY = isMac ? "⌘" : "Ctrl";
const kbd = (k: string) => (isMac ? `⌘${k}` : `Ctrl ${k}`);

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
  /** số từ trước mỗi khối, theo chương */
  cum: [] as number[][],
  chapterStart: [] as number[],
  totalWords: 1,
  pos: { chapter: 0, block: 0 } as Progress,
  loading: false,
  panel: "toc" as "toc" | "search",
};

const win = getCurrentWindow();
const $ = <T extends HTMLElement = HTMLElement>(sel: string) => document.querySelector(sel) as T;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

// =============================================================== khung giao diện

function shell() {
  $("#app").innerHTML = `
  <aside id="sidebar">
    <div class="side-top" data-tauri-drag-region>
      <button class="ib" id="b-panel" title="${tr("Ẩn sidebar ({k}+B)", { k: KEY })}">${icons.panel}</button>
      <button class="ib" id="b-back" title="${tr("Chương trước (←)")}">${icons.back}</button>
      <button class="ib" id="b-fwd" title="${tr("Chương sau (→)")}">${icons.forward}</button>
      <div class="grow" data-tauri-drag-region></div>
    </div>
    <nav class="side-nav">
      <button class="nav-item" id="n-file">${icons.plus}<span>${tr("Mở file")}</span><kbd>${kbd("O")}</kbd></button>
      <button class="nav-item" id="n-folder">${icons.folderOpen}<span>${tr("Mở thư mục")}</span></button>
      <button class="nav-item" id="n-search">${icons.search}<span>${tr("Tìm trong sách")}</span><kbd>${kbd("F")}</kbd></button>
      <button class="nav-item" id="n-toc">${icons.toc}<span>${tr("Mục lục")}</span><kbd>T</kbd></button>
    </nav>
    <div class="side-scroll">
      <div id="recent-wrap">
        <div class="sec-head"><span>${tr("Đang đọc")}</span></div>
        <div id="recent"></div>
      </div>
      <div class="sec-head" style="margin-top:12px">
        <span id="folder-name" class="ellipsis"></span>
        <span class="grow"></span>
        <button class="ib" id="b-refresh" title="${tr("Quét lại thư mục")}">${icons.refresh}</button>
      </div>
      <div id="tree"></div>
    </div>
    <div id="update" hidden></div>
    <div class="side-foot">
      <span class="ellipsis dim" id="folder-path"></span>
    </div>
  </aside>
  <main id="main">
    <header class="main-head" data-tauri-drag-region>
      <button class="ib" id="b-side-open" title="${tr("Hiện sidebar ({k}+B)", { k: KEY })}">${icons.panel}</button>
      <span class="title" id="title"></span>
      <div class="grow" data-tauri-drag-region></div>
      <button class="ib" id="b-aa" title="${tr("Cài đặt chữ")}">${icons.aa}</button>
      <button class="ib" id="b-toc" title="${tr("Mục lục (T)")}">${icons.toc}</button>
    </header>
    <div id="scroller" tabindex="-1">
      <div id="content"></div>
    </div>
    <div id="bottom">
      <div class="composer">
        <span class="lead">${icons.search}</span>
        <input id="search" placeholder="${tr("Tìm trong sách…")}" spellcheck="false" />
      </div>
      <div class="status">
        <span class="it">${icons.folder}<span id="s-folder"></span></span>
        <span class="it">${icons.book}<span id="s-chapter"></span></span>
        <span class="grow"></span>
        <span class="meter"><i id="s-meter"></i></span>
        <span class="dim" id="s-pct"></span>
        <button class="it model" id="s-font"></button>
      </div>
    </div>
  </main>
  <aside id="panel">
    <div class="panel-drag" data-tauri-drag-region></div>
    <header class="panel-head" data-tauri-drag-region>
      <div class="tabs">
        <button id="tab-toc">${tr("Mục lục")}</button>
        <button id="tab-search">${tr("Tìm kiếm")}</button>
      </div>
      <div style="flex:1;align-self:stretch" data-tauri-drag-region></div>
      <button class="ib" id="p-close">${icons.close}</button>
    </header>
    <div id="panel-body"></div>
  </aside>
  <div id="winctl">
    <button class="ib" id="w-full" title="${tr("Toàn màn hình (F11)")}">${icons.expand}</button>
    <button class="circle" id="w-min">${icons.min}</button>
    <button class="circle" id="w-max">${icons.max}</button>
    <button class="circle x" id="w-close">${icons.winx}</button>
  </div>
  <div id="aa-pop" hidden></div>`;
  document.body.insertAdjacentHTML(
    "beforeend",
    `<div id="toast"></div><div id="drop" hidden>${tr("Thả file sách (EPUB, PDF, FB2, MOBI, TXT, RTF) để mở")}</div>`,
  );
}

// =============================================================== hiển thị nội dung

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

/** Mỗi khối có data-i = chỉ số khối trong chương, dùng để lưu và khôi phục vị trí. */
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

// =============================================================== sách & vị trí đọc

const chapters = () => st.book?.chapters ?? [];

function indexBook(book: Book) {
  st.cum = [];
  st.chapterStart = [];
  let total = 0;
  for (const ch of book.chapters) {
    st.chapterStart.push(total);
    const arr: number[] = [];
    let acc = 0;
    for (const b of ch.blocks) {
      arr.push(acc);
      acc += countWords(blockText(b));
    }
    arr.push(acc);
    st.cum.push(arr);
    total += acc;
  }
  st.totalWords = Math.max(1, total);
}

function pctOf(p: Progress): number {
  const c = Math.min(p.chapter, st.cum.length - 1);
  if (c < 0) return 0;
  const arr = st.cum[c];
  // ở khối cuối chương thì tính là đã đọc hết chương
  const atEnd = p.block >= arr.length - 2;
  const within = atEnd ? arr[arr.length - 1] : arr[Math.min(p.block, arr.length - 1)];
  return (st.chapterStart[c] + within) / st.totalWords;
}

let saveTimer = 0;
function saveProgress() {
  if (!st.book) return;
  clearTimeout(saveTimer);
  const id = st.book.id;
  const p: Progress = { ...st.pos, pct: pctOf(st.pos) };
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

// "fb2.zip" chỉ dùng cho cây thư mục; hộp thoại mở file lọc theo phần đuôi cuối nên dùng "zip" thì quá rộng
const BOOK_EXTS = ["epub", "pdf", "fb2", "fbz", "mobi", "prc", "azw", "txt", "rtf"];
const BOOK_EXT_RE = /\.(epub|pdf|fb2\.zip|fb2|fbz|mobi|prc|azw|txt|rtf)$/i;
const isBook = (p: string) => BOOK_EXT_RE.test(p);

async function openPath(path: string, reparse = false) {
  if (st.loading) return;
  const lower = path.toLowerCase();
  if (!isBook(lower)) return toast(tr("Chỉ mở được EPUB, PDF, FB2, MOBI, TXT và RTF"));
  if (!reparse && st.book?.path === path) return;
  st.loading = true;
  try {
    let book: Book | null = null;
    if (!reparse) {
      const id = await api.findBook(path);
      if (id) book = await api.loadBook(id).catch(() => null);
    }
    if (!book) {
      showLoading(tr("Đang mở…"));
      if (!lower.endsWith(".pdf")) {
        book = await api.importBook(path);
      } else {
        const { parsePdf } = await import("./pdf");
        const data = await api.readFile(path);
        const parsed = await parsePdf(data, path, (d, t) => showLoading(tr("Đang đọc PDF… {d}/{n} trang", { d, n: t })));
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
    // bản lưu bị mất: đọc lại từ file gốc
    const e = st.lib.find((x) => x.id === id);
    if (e) openPath(e.path, true);
  }
}

function setBook(book: Book) {
  st.book = book;
  indexBook(book);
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
    filters: [{ name: tr("Sách"), extensions: BOOK_EXTS.flatMap((e) => [e, e.toUpperCase()]) }],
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
  $("#s-font").innerHTML = `${icons.aa}<span>${s.fontSize}</span>`;
}

function percent(p: Progress | null | undefined) {
  return p && typeof p.pct === "number" ? `${Math.round(p.pct * 100)}%` : "";
}

function renderRecent() {
  const box = $("#recent");
  box.innerHTML = "";
  const items = st.lib.slice(0, 6);
  $("#recent-wrap").hidden = items.length === 0;
  for (const e of items) {
    const b = el("button", "sess flat" + (e.id === st.book?.id ? " cur" : ""));
    b.title = e.path;
    b.append(el("span", "name", e.title), el("span", "pct", percent(e.progress)));
    const x = el("span", "act");
    x.innerHTML = icons.close;
    x.title = tr("Bỏ khỏi danh sách");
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
  box.innerHTML = "";
  const t = st.tree;
  $("#folder-name").textContent = t ? t.name : tr("Chưa chọn thư mục");
  $("#folder-path").textContent = st.settings.folder.replace(/^(\/home\/[^/]+|\/Users\/[^/]+|[A-Za-z]:\\Users\\[^\\]+)/, "~");
  if (!t) return;
  if (!t.dirs.length && !t.files.length) {
    box.append(el("div", "empty", tr("Không có file sách nào trong thư mục này.")));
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
      chev.innerHTML = icons.chevronRight;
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
      ic.innerHTML = icons.file;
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
  c.innerHTML = "";
  if (!st.book) {
    const w = el("div", "welcome");
    w.append(el("h1", "", "Reader"));
    w.append(el("p", "", tr("Chọn một cuốn sách ở cột bên trái, mở file bằng {k}+O, hoặc kéo thả file sách vào đây.", { k: KEY })));
    if (st.lib[0]) {
      const e = st.lib[0];
      const b = el("button", "resume");
      b.append(el("span", "", tr("Đọc tiếp: ")), el("strong", "", e.title), el("span", "dim", `  ${percent(e.progress)}`));
      b.onclick = () => openEntry(e.id);
      w.append(b);
    }
    c.append(w);
    $("#title").textContent = "Reader";
    return;
  }
  // hiển thị liền mạch: chỉ dựng chương hiện tại, chương trước/sau được nạp dần khi cuộn (fillChapters)
  const ci = st.pos.chapter;
  loaded = { from: ci, to: ci };
  c.append(chapterSection(ci));
  if (continuous()) {
    const end = el("div", "book-end dim", tr("Hết sách"));
    end.id = "book-end";
    c.append(end);
    syncBookEnd();
  } else c.append(chapterNav(ci));
  updateTitle();
}

const continuous = () => st.settings.scroll === "continuous";

/** Nút chương trước / sau ở cuối chương (chế độ đọc từng chương). */
function chapterNav(ci: number): HTMLElement {
  const nav = el("div", "chapter-nav");
  if (ci > 0) {
    const prev = el("button", "nav-btn");
    prev.append(el("span", "dim", tr("← Chương trước")), el("span", "", chapters()[ci - 1].title));
    prev.onclick = () => gotoChapter(ci - 1);
    nav.append(prev);
  } else nav.append(el("span"));
  if (ci + 1 < chapters().length) {
    const next = el("button", "nav-btn right");
    next.append(el("span", "dim", tr("Chương sau →")), el("span", "", chapters()[ci + 1].title));
    next.onclick = () => gotoChapter(ci + 1);
    nav.append(next);
  } else nav.append(el("span", "end dim", tr("Hết sách")));
  return nav;
}

/** Một chương trong vùng đọc: <section data-ch>, các khối bên trong có data-i. */
function chapterSection(ci: number): HTMLElement {
  const ch = chapters()[ci];
  const sec = el("section", "chap");
  sec.dataset.ch = String(ci);
  // chương không tự có tiêu đề (hay gặp ở PDF) thì thêm tiêu đề để thấy ranh giới chương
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
  $("#title").innerHTML = "";
  $("#title").append(el("span", "", st.book.title), el("span", "dim", `  ·  ${ch.title}`));
  win.setTitle(`${ch.title} — ${st.book.title}`).catch(() => {});
}

function showLoading(text: string) {
  const c = $("#content");
  c.innerHTML = "";
  const w = el("div", "welcome");
  const th = el("div", "thinking");
  th.append(el("span", "spark"), el("span", "shimmer", text));
  w.append(th);
  c.append(w);
}

function renderStatus() {
  $("#s-folder").textContent = st.tree?.name ?? "";
  if (!st.book) {
    $("#s-chapter").textContent = tr("Chưa mở sách");
    $("#s-meter").style.width = "0%";
    $("#s-pct").textContent = "";
    return;
  }
  // chỉ ghi số thứ tự: tên chương (vd "Chương 19") có thể lệch số với vị trí khi sách có phần "Mở đầu"
  $("#s-chapter").textContent = `${st.pos.chapter + 1}/${chapters().length}`;
  $("#s-chapter").title = chapters()[st.pos.chapter]?.title ?? "";
  const p = Math.round(pctOf(st.pos) * 100);
  $("#s-meter").style.width = `${p}%`;
  $("#s-pct").textContent = `${p}%`;
}

// ---- panel bên phải: mục lục / tìm kiếm

let searchResults: { c: number; i: number; snip: string }[] = [];
let lastQuery = "";

function renderPanel() {
  $("#tab-toc").classList.toggle("on", st.panel === "toc");
  $("#tab-search").classList.toggle("on", st.panel === "search");
  const body = $("#panel-body");
  body.innerHTML = "";
  if (!st.book) {
    body.append(el("div", "empty", tr("Chưa mở sách.")));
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
      body.append(el("div", "empty", tr("Gõ từ khóa vào ô tìm kiếm phía dưới rồi bấm Enter. Không phân biệt dấu.")));
      return;
    }
    const n = searchResults.length;
    body.append(el("div", "empty", n ? tr("{n} kết quả cho “{q}”", { n: `${n}${n >= 200 ? "+" : ""}`, q: lastQuery }) : tr("Không tìm thấy “{q}”", { q: lastQuery })));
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
  searchResults = [];
  if (lastQuery) {
    const fq = fold(lastQuery);
    outer: for (let c = 0; c < chapters().length; c++) {
      const blocks = chapters()[c].blocks;
      for (let i = 0; i < blocks.length; i++) {
        const text = blockText(blocks[i]).normalize("NFC");
        const idx = fold(text).indexOf(fq);
        if (idx >= 0) {
          const s = Math.max(0, idx - 50);
          searchResults.push({ c, i, snip: (s > 0 ? "…" : "") + text.slice(s, idx + fq.length + 80) + "…" });
          if (searchResults.length >= 200) break outer;
        }
      }
    }
  }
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

// =============================================================== điều hướng & cuộn

/** Các chương đang có trong vùng đọc (liền nhau). */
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
  // hai lượt: lượt đầu có thể chưa cuộn tới được khối gần cuối chương (chưa nạp chương sau),
  // fillChapters nạp thêm rồi lượt hai đo lại và cuộn đúng chỗ
  ignoreScroll = true;
  let e: HTMLElement | null | undefined = null;
  for (let pass = 0; pass < 2; pass++) {
    fillChapters();
    const sec = sectionOf(c);
    // khối đầu chương thì cuộn tới phần tử đầu tiên của chương (tiêu đề chương nếu có)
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

/** Nạp thêm chương trước/sau khi cuộn gần mép, bỏ bớt chương ở xa; giữ nguyên chỗ đang đọc. */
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
  // chờ phông chữ tải xong: phông đổi sau khi đã cuộn sẽ làm chữ phía trên dài ra, lệch chỗ đang đọc
  const pos = { ...st.pos };
  const go = () => requestAnimationFrame(() => scrollToBlock(pos.chapter, pos.block));
  document.fonts.ready.then(go, go);
}

/** Tìm khối đầu tiên đang hiện ở mép trên vùng đọc (chương + chỉ số khối). */
function topPos(): Progress {
  const sc = $("#scroller");
  const items = document.querySelectorAll<HTMLElement>("#content [data-i]");
  if (!items.length) return { ...st.pos };
  const at = (e: HTMLElement): Progress => ({
    chapter: Number(e.closest<HTMLElement>("[data-ch]")?.dataset.ch ?? st.pos.chapter),
    block: Number(e.dataset.i),
  });
  // cuộn tới đáy ở chương cuối thì coi như đã ở khối cuối sách
  if ((loaded.to === chapters().length - 1 || !continuous()) && sc.scrollTop > 0 && sc.scrollTop + sc.clientHeight >= sc.scrollHeight - 4) {
    return at(items[items.length - 1]);
  }
  // scrollToBlock đặt khối cách mép trên 24px; ngưỡng phải lớn hơn thế, nếu không khối liền trước
  // (đáy chỉ cách mép vài px) sẽ bị tính là khối đang đọc và vị trí lùi dần mỗi lần mở lại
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

/** Đổi cài đặt chữ nhưng giữ nguyên đoạn đang đọc. */
function changeSetting<K extends keyof Settings>(k: K, v: Settings[K]) {
  const keep = { ...st.pos };
  st.settings[k] = v;
  saveSettings();
  applySettings();
  renderAaPop();
  if (st.book && k === "scroll") renderContent();
  if (st.book) requestAnimationFrame(() => scrollToBlock(keep.chapter, keep.block));
}

// =============================================================== bảng cài đặt chữ

/** Phông đóng gói sẵn trong app (đều có dấu tiếng Việt). */
const BUILTIN_FONTS: [string, string][] = [
  ["Nunito Sans Variable", "Nunito Sans"],
  ["Be Vietnam Pro", "Be Vietnam Pro"],
  ["Inter Variable", "Inter"],
  ["Literata Variable", "Literata (có chân)"],
];
let systemFonts: string[] = [];

const cssFamily = (f: string) => `"${f.replace(/["\\]/g, "")}"`;

function fontSelect(value: string, onChange: (v: string) => void): HTMLSelectElement {
  const sel = el("select", "font-sel");
  const g1 = el("optgroup");
  g1.label = tr("Có sẵn trong Reader");
  for (const [v, l] of BUILTIN_FONTS) {
    const o = el("option", "", tr(l));
    o.value = v;
    o.style.fontFamily = cssFamily(v);
    g1.append(o);
  }
  sel.append(g1);
  if (systemFonts.length) {
    const g2 = el("optgroup");
    g2.label = tr("Đã cài trên máy");
    for (const f of systemFonts) {
      const o = el("option", "", f);
      o.value = f;
      g2.append(o);
    }
    sel.append(g2);
  }
  if (![...sel.options].some((o) => o.value === value)) {
    const o = el("option", "", tr("{f} (không tìm thấy)", { f: value }));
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
  pop.innerHTML = "";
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
  row(tr("Cỡ chữ"), stepper(`${s.fontSize}`, () => changeSetting("fontSize", clamp(s.fontSize - 1, 12, 32)), () => changeSetting("fontSize", clamp(s.fontSize + 1, 12, 32))));
  row(tr("Giãn dòng"), stepper(s.lineHeight.toFixed(1), () => changeSetting("lineHeight", lh(-0.1)), () => changeSetting("lineHeight", lh(0.1))));
  row(tr("Độ rộng"), stepper(`${s.width}`, () => changeSetting("width", clamp(s.width - 40, 480, 1200)), () => changeSetting("width", clamp(s.width + 40, 480, 1200))));
  row(tr("Phông đọc"), fontSelect(s.font, (v) => changeSetting("font", v)));
  row(tr("Phông giao diện"), fontSelect(s.uiFont, (v) => changeSetting("uiFont", v)));
  row(
    tr("Chuyển chương"),
    btn(tr("Từng chương"), () => changeSetting("scroll", "chapter"), s.scroll === "chapter"),
    btn(tr("Cuộn liền"), () => changeSetting("scroll", "continuous"), s.scroll === "continuous"),
  );
  row(tr("Căn lề"), btn(tr("Trái"), () => changeSetting("align", "left"), s.align === "left"), btn(tr("Đều hai bên"), () => changeSetting("align", "justify"), s.align === "justify"));
  const themes: [Theme, string][] = [["auto", tr("Tự động")], ["light", tr("Sáng")], ["sepia", tr("Giấy")], ["dark", tr("Tối")]];
  row(tr("Nền"), ...themes.map(([t, l]) => btn(l, () => changeSetting("theme", t), s.theme === t)));
  row(
    "Ngôn ngữ / Language",
    btn("Tiếng Việt", () => switchLang("vi"), getLang() === "vi"),
    btn("English", () => switchLang("en"), getLang() === "en"),
  );
  row(
    appVersion ? tr("Cập nhật · {v}", { v: appVersion }) : tr("Cập nhật"),
    btn(tr("Tự kiểm tra"), () => changeSetting("autoUpdate", !s.autoUpdate), s.autoUpdate),
    btn(tr("Kiểm tra ngay"), () => checkUpdate(true)),
  );
  const reset = el("button", "reset", tr("Khôi phục mặc định"));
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

// =============================================================== tiện ích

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
    $("#w-max").innerHTML = (await win.isMaximized()) ? icons.restore : icons.max;
  } catch {
    /* bỏ qua */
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
  on("#b-refresh", () => loadTree().then(() => toast(tr("Đã quét lại thư mục"))));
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
      // đưa phím cuộn về vùng đọc dù focus đang ở đâu
      const sc = $("#scroller");
      if (document.activeElement !== sc) sc.focus({ preventScroll: true });
    }
  });

  // đóng cửa sổ: ghi vị trí đọc ngay, không chờ hẹn giờ
  win.onCloseRequested(async () => {
    clearTimeout(saveTimer);
    clearTimeout(settingsTimer);
    if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: pctOf(st.pos) }).catch(() => {});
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

// =============================================================== khởi động

async function init() {
  let saved: Partial<Settings> = {};
  try {
    saved = await api.getSettings();
  } catch (e) {
    console.error(e);
  }
  // người dùng cũ (đã có cài đặt, chưa có lang) giữ tiếng Việt; lần chạy đầu thì theo ngôn ngữ hệ thống
  const lang: Lang = saved.lang === "en" || saved.lang === "vi" ? saved.lang : Object.keys(saved).length ? "vi" : systemLang();
  setLang(lang);
  api.setLang(lang).catch(() => {});
  if (isMac) document.documentElement.classList.add("mac");
  shell();
  try {
    st.settings = { ...DEFAULTS, ...saved, lang };
    // cài đặt cũ lưu "serif"/"sans"
    if (st.settings.font === "serif") st.settings.font = DEFAULTS.font;
    if (st.settings.font === "sans") st.settings.font = DEFAULTS.uiFont;
    st.lib = await api.library();
  } catch (e) {
    console.error(e);
  }
  bind();
  // phòng khi trình quản lý cửa sổ bỏ qua "maximized" lúc tạo cửa sổ
  win.isMaximized().then((m) => (m ? undefined : win.maximize())).catch(() => {});
  renderAll();
  api.listFonts().then((f) => (systemFonts = f)).catch(() => {});
  await loadTree();
  api.appVersion().then((v) => (appVersion = v)).catch(() => {});
  // mở lại cuốn đọc gần nhất, đúng chỗ đang đọc
  if (st.lib[0]) await openEntry(st.lib[0].id);
  // kiểm tra bản mới sau khi đã mở sách, tối đa một lần mỗi ngày
  if (st.settings.autoUpdate && Date.now() - (st.settings.lastUpdateCheck || 0) > 24 * 3600 * 1000) {
    setTimeout(() => checkUpdate(false), 3000);
  }
}

/** Đổi ngôn ngữ: lưu vị trí đọc và cài đặt rồi tải lại giao diện. */
async function switchLang(l: Lang) {
  if (l === getLang()) return;
  st.settings.lang = l;
  clearTimeout(saveTimer);
  clearTimeout(settingsTimer);
  if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: pctOf(st.pos) }).catch(() => {});
  await api.saveSettings(st.settings).catch(() => {});
  location.reload();
}

// =============================================================== cập nhật

let appVersion = "";
let updating = false;

/** manual: người dùng bấm "Kiểm tra ngay" → báo cả khi không có bản mới hoặc lỗi mạng. */
async function checkUpdate(manual: boolean) {
  if (updating) return;
  if (manual) toast(tr("Đang kiểm tra bản mới…"));
  try {
    const info = await api.checkUpdate();
    st.settings.lastUpdateCheck = Date.now();
    saveSettings();
    if (info) showUpdate(info);
    else if (manual) toast(`${tr("Đang dùng bản mới nhất")}${appVersion ? ` (${appVersion})` : ""}`);
  } catch (e) {
    if (manual) toast(String(e));
  }
}

function showUpdate(info: UpdateInfo) {
  const box = $("#update");
  box.innerHTML = "";
  box.hidden = false;
  const head = el("div", "up-head");
  head.append(el("span", "spark"), el("strong", "", tr("Có bản mới {v}", { v: info.version })));
  const sub = el("div", "up-sub dim", `${tr("Đang dùng {v}", { v: info.current })}${info.size ? ` · ${(info.size / 1048576).toFixed(1)} MB` : ""}`);
  sub.title = info.notes;
  const actions = el("div", "up-actions");
  const later = el("button", "seg", tr("Để sau"));
  later.onclick = () => (box.hidden = true);
  const go = el("button", "seg on", tr("Cập nhật ngay"));
  go.onclick = () => runUpdate(info);
  actions.append(later, go);
  box.append(head, sub, actions);
}

async function runUpdate(info: UpdateInfo) {
  if (updating) return;
  updating = true;
  const box = $("#update");
  box.innerHTML = "";
  const th = el("div", "thinking");
  th.append(el("span", "spark"), el("span", "shimmer", tr("Đang tải và cài {v}…", { v: info.version })));
  const hint = isMac ? "File .dmg sẽ mở ra trong Finder." : /Windows/i.test(navigator.userAgent) ? "Bộ cài sẽ mở ra, Reader sẽ tự đóng." : "Ubuntu sẽ hỏi mật khẩu để cài.";
  box.append(th, el("div", "up-sub dim", tr(hint)));
  try {
    const r = await api.applyUpdate();
    // ghi vị trí đọc trước khi mở lại / thoát app
    clearTimeout(saveTimer);
    if (st.book) await api.setProgress(st.book.id, { ...st.pos, pct: pctOf(st.pos) }).catch(() => {});
    await api.saveSettings(st.settings).catch(() => {});
    if (r.mode === "launched") {
      // Windows: bộ cài đã mở, thoát để nó thay được file
      setTimeout(() => api.exitApp(), 600);
      return;
    }
    box.innerHTML = "";
    const head = el("div", "up-head");
    const actions = el("div", "up-actions");
    if (r.mode === "opened") {
      head.append(el("strong", "", tr("Đã mở file cài {v}", { v: r.version })));
      box.append(head, el("div", "up-sub dim", tr("Thoát Reader, kéo Reader vào Applications (thay bản cũ) rồi mở lại.")));
      const quit = el("button", "seg on", tr("Thoát Reader"));
      quit.onclick = () => api.exitApp();
      actions.append(quit);
    } else {
      head.append(el("strong", "", tr("Đã cài bản {v}", { v: r.version })));
      box.append(head);
      const restart = el("button", "seg on", tr("Mở lại để dùng bản mới"));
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
