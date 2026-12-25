// Only for `npm run dev` in an ordinary browser (without Tauri): stands in for the Rust side,
// to look at the interface. It is not in the built app.
if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
  const { mockIPC, mockWindows } = await import("@tauri-apps/api/mocks");
  mockWindows("main");
  // ?demo: fixed sample data (the book in docs/demo) for screenshots; ?demo&theme=dark for the dark theme
  const q = new URLSearchParams(location.search);
  const demo = q.has("demo");
  const mem = new Map<string, string>();
  const kv = demo ? { getItem: (k: string) => mem.get(k) ?? null, setItem: (k: string, v: string) => void mem.set(k, v) } : localStorage;
  const ls = (k: string, d: unknown) => JSON.parse(kv.getItem(k) ?? "null") ?? d;
  const set = (k: string, v: unknown) => kv.setItem(k, JSON.stringify(v));
  const DEMO_DIR = "/home/dev/Sách";
  const DEMO_BOOK = "docs/demo/Phố cũ mùa thu.txt";
  const jsonUrl = (path: string) => (path.startsWith("docs/") ? `/${path}.json` : `/dev-samples/${path}.json`);
  const fnv = (s: string) => {
    let h = 2166136261;
    for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
    return (h >>> 0).toString(16);
  };
  const books = new Map<string, any>();
  const store = (book: any) => {
    book.id = fnv(book.path);
    books.set(book.id, book);
    const lib = ls("lib", []) as any[];
    if (!lib.find((e) => e.id === book.id))
      lib.push({ id: book.id, title: book.title, author: book.author, format: book.format, path: book.path, alias: "", added: 0, opened: Date.now(), progress: null });
    set("lib", lib);
    return book;
  };
  if (demo) {
    const entry = (title: string, author: string, format: string, path: string, pct: number, opened: number) =>
      ({ id: fnv(path), title, author, format, path, alias: "", added: 0, opened, progress: pct ? { chapter: path === DEMO_BOOK ? 1 : 0, block: 0, pct } : null });
    set("lib", [
      entry("Phố cũ mùa thu", "", "txt", DEMO_BOOK, 0.31, 5),
      entry("Truyện Kiều", "Nguyễn Du", "epub", `${DEMO_DIR}/Văn học Việt Nam/Truyện Kiều.epub`, 0.64, 4),
      entry("Số đỏ", "Vũ Trọng Phụng", "pdf", `${DEMO_DIR}/Văn học Việt Nam/Số đỏ.pdf`, 0.12, 3),
      entry("Tắt đèn", "Ngô Tất Tố", "fb2", `${DEMO_DIR}/Văn học Việt Nam/Tắt đèn.fb2`, 1, 2),
    ]);
    const s = { folder: DEMO_DIR, toc: !q.has("notoc"), theme: q.get("theme") ?? "light", lang: q.get("lang") ?? "vi", expanded: [`${DEMO_DIR}/Văn học Việt Nam`] };
    set("settings", s);
  }
  mockIPC(
    async (cmd, a: any) => {
      switch (cmd) {
        // ?update: pretend there is a new version; ?update=fail: pretend Cancel was pressed in the password dialog
        case "app_info": return "0.0.0-dev";
        case "check_update":
          return q.has("update") ? { version: "9.9.9", current: "0.0.0-dev", notes: "Bản thử", page: "", size: 4_200_000 } : null;
        case "apply_update":
          await new Promise((r) => setTimeout(r, 1500));
          if (q.get("update") === "fail") throw "Đã huỷ cập nhật";
          return { version: "9.9.9", mode: q.get("mode") ?? "installed" };
        case "restart_app": return location.reload();
        case "list_fonts": return ["DejaVu Sans", "Noto Sans", "Noto Serif", "Ubuntu"];
        case "default_dir": return demo ? DEMO_DIR : "/home/dev/Documents";
        case "scan_dir": {
          const f = (dir: string, n: string) => ({ name: n, path: `${dir}/${n}`, size: 0, mtime: 0 });
          if (demo) {
            const vh = `${DEMO_DIR}/Văn học Việt Nam`;
            return {
              name: "Sách", path: DEMO_DIR,
              dirs: [
                { name: "Ghi chép", path: `${DEMO_DIR}/Ghi chép`, dirs: [], files: [f(`${DEMO_DIR}/Ghi chép`, "Sổ tay đọc sách.rtf")] },
                { name: "Văn học Việt Nam", path: vh, dirs: [], files: ["Chí Phèo.mobi", "Số đỏ.pdf", "Tắt đèn.fb2", "Truyện Kiều.epub"].map((n) => f(vh, n)) },
              ],
              files: [{ name: "Phố cũ mùa thu.txt", path: DEMO_BOOK, size: 0, mtime: 0 }],
            };
          }
          return {
            name: "Documents", path: a.path,
            dirs: [{ name: "Truyện", path: a.path + "/Truyện", dirs: [], files: [{ name: "sample.epub", path: "sample.epub", size: 0, mtime: 0 }] }],
            files: ["sample.pdf", "sample.fb2", "sample.mobi", "sample.txt", "sample.rtf"].map((n) => ({ name: n, path: n, size: 0, mtime: 0 })),
          };
        }
        case "get_settings": return ls("settings", {});
        case "save_settings": return set("settings", a.settings);
        case "library": return ls("lib", []);
        case "find_book": return books.has(fnv(a.path)) ? fnv(a.path) : null;
        case "load_book": {
          if (!books.has(a.id)) {
            const e = (ls("lib", []) as any[]).find((x) => x.id === a.id);
            if (e && e.format !== "pdf") store({ ...(await (await fetch(jsonUrl(e.path))).json()), path: e.path });
            else throw "Sách không còn trong thư viện";
          }
          return books.get(a.id);
        }
        case "import_book": return store({ ...(await (await fetch(jsonUrl(a.path))).json()), path: a.path });
        case "save_book": return store(a.book);
        case "read_file": return (await fetch(`/dev-samples/${a.path}`)).arrayBuffer();
        case "update_entry": {
          const lib = ls("lib", []) as any[];
          const e = lib.find((x) => x.id === a.id);
          if (e) {
            if (a.alias != null) e.alias = a.alias;
            if (a.progress != null) e.progress = a.progress;
          }
          return set("lib", lib);
        }
        case "remove_book": return set("lib", (ls("lib", []) as any[]).filter((x) => x.id !== a.id));
        default: return null;
      }
    },
    { shouldMockEvents: true },
  );
}
export {};
