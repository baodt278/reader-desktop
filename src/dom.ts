import { tr } from "./i18n";
import { icons, type IconName } from "./icons";
import { KEY, kbd } from "./platform";

// The only file that writes HTML: the fixed frame and the icons, both drawn in the code.
// Text from books, files and settings always goes in as text, through el().

/** Makes an element. The text becomes a text node, so nothing in a book or a file name can bring HTML in. */
export function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text?: string): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

/** Replaces what is in an element with an icon. */
export function setIcon(target: HTMLElement, name: IconName) {
  target.innerHTML = icons[name];
}

/** The parts of the window that are always there. No style="..." in here, the csp does not allow it. */
export function buildShell(app: HTMLElement) {
  app.innerHTML = `
  <aside id="sidebar">
    <div class="side-top" data-tauri-drag-region>
      <button class="ib" id="b-panel" title="${tr("Hide sidebar ({k}+B)", "Ẩn sidebar ({k}+B)", { k: KEY })}">${icons.panel}</button>
      <button class="ib" id="b-back" title="${tr("Previous chapter (←)", "Chương trước (←)")}">${icons.back}</button>
      <button class="ib" id="b-fwd" title="${tr("Next chapter (→)", "Chương sau (→)")}">${icons.forward}</button>
      <div class="grow" data-tauri-drag-region></div>
    </div>
    <nav class="side-nav">
      <button class="nav-item" id="n-file">${icons.plus}<span>${tr("Open file", "Mở file")}</span><kbd>${kbd("O")}</kbd></button>
      <button class="nav-item" id="n-folder">${icons.folderOpen}<span>${tr("Open folder", "Mở thư mục")}</span></button>
      <button class="nav-item" id="n-search">${icons.search}<span>${tr("Search in book", "Tìm trong sách")}</span><kbd>${kbd("F")}</kbd></button>
      <button class="nav-item" id="n-toc">${icons.toc}<span>${tr("Contents", "Mục lục")}</span><kbd>T</kbd></button>
    </nav>
    <div class="side-scroll">
      <div id="recent-wrap">
        <div class="sec-head"><span>${tr("Reading", "Đang đọc")}</span></div>
        <div id="recent"></div>
      </div>
      <div class="sec-head folder-head">
        <span id="folder-name" class="ellipsis"></span>
        <span class="grow"></span>
        <button class="ib" id="b-refresh" title="${tr("Rescan folder", "Quét lại thư mục")}">${icons.refresh}</button>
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
      <button class="ib" id="b-side-open" title="${tr("Show sidebar ({k}+B)", "Hiện sidebar ({k}+B)", { k: KEY })}">${icons.panel}</button>
      <span class="title" id="title"></span>
      <div class="grow" data-tauri-drag-region></div>
      <button class="ib" id="b-aa" title="${tr("Text settings", "Cài đặt chữ")}">${icons.aa}</button>
      <button class="ib" id="b-toc" title="${tr("Contents (T)", "Mục lục (T)")}">${icons.toc}</button>
    </header>
    <div id="scroller" tabindex="-1">
      <div id="content"></div>
    </div>
    <div id="bottom">
      <div class="composer">
        <span class="lead">${icons.search}</span>
        <input id="search" placeholder="${tr("Search in book…", "Tìm trong sách…")}" spellcheck="false" />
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
        <button id="tab-toc">${tr("Contents", "Mục lục")}</button>
        <button id="tab-search">${tr("Search", "Tìm kiếm")}</button>
      </div>
      <div class="panel-grow" data-tauri-drag-region></div>
      <button class="ib" id="p-close">${icons.close}</button>
    </header>
    <div id="panel-body"></div>
  </aside>
  <div id="winctl">
    <button class="ib" id="w-full" title="${tr("Full screen (F11)", "Toàn màn hình (F11)")}">${icons.expand}</button>
    <button class="circle" id="w-min">${icons.min}</button>
    <button class="circle" id="w-max">${icons.max}</button>
    <button class="circle x" id="w-close">${icons.winx}</button>
  </div>
  <div id="aa-pop" hidden></div>`;
  const toast = el("div");
  toast.id = "toast";
  const drop = el("div", "", tr("Drop a book (EPUB, PDF, FB2, MOBI, TXT, RTF) to open it", "Thả file sách (EPUB, PDF, FB2, MOBI, TXT, RTF) để mở"));
  drop.id = "drop";
  drop.hidden = true;
  document.body.append(toast, drop);
}
