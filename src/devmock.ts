// Chỉ dùng khi chạy `npm run dev` trong trình duyệt thường (không có Tauri):
// giả lập backend để xem giao diện. Không có mặt trong bản build.
if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
  const { mockIPC, mockWindows } = await import("@tauri-apps/api/mocks");
  mockWindows("main");
  const ls = (k: string, d: unknown) => JSON.parse(localStorage.getItem(k) ?? "null") ?? d;
  const set = (k: string, v: unknown) => localStorage.setItem(k, JSON.stringify(v));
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
  mockIPC(
    async (cmd, a: any) => {
      switch (cmd) {
        case "list_fonts": return ["DejaVu Sans", "Noto Sans", "Noto Serif", "Ubuntu"];
        case "default_dir": return "/home/dev/Documents";
        case "scan_dir":
          return {
            name: "Documents", path: a.path,
            dirs: [{ name: "Truyện", path: a.path + "/Truyện", dirs: [], files: [{ name: "sample.epub", path: "sample.epub", size: 0, mtime: 0 }] }],
            files: ["sample.pdf", "sample.fb2", "sample.mobi", "sample.txt", "sample.rtf"].map((n) => ({ name: n, path: n, size: 0, mtime: 0 })),
          };
        case "get_settings": return ls("settings", {});
        case "save_settings": return set("settings", a.settings);
        case "library": return ls("lib", []);
        case "find_book": return books.has(fnv(a.path)) ? fnv(a.path) : null;
        case "load_book": {
          if (!books.has(a.id)) {
            const e = (ls("lib", []) as any[]).find((x) => x.id === a.id);
            if (e && e.format !== "pdf") store({ ...(await (await fetch(`/dev-samples/${e.path}.json`)).json()), path: e.path });
            else throw "Sách không còn trong thư viện";
          }
          return books.get(a.id);
        }
        case "import_book": return store({ ...(await (await fetch(`/dev-samples/${a.path}.json`)).json()), path: a.path });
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
