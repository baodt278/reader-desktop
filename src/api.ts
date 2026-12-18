import { invoke } from "@tauri-apps/api/core";
import type { Book, DirNode, LibEntry, Progress, Settings, UpdateInfo } from "./types";

export const api = {
  importBook: (path: string) => invoke<Book>("import_book", { path }),
  saveBook: (book: Book) => invoke<Book>("save_book", { book }),
  findBook: (path: string) => invoke<string | null>("find_book", { path }),
  readFile: (path: string) => invoke<ArrayBuffer>("read_file", { path }),
  library: () => invoke<LibEntry[]>("library"),
  loadBook: (id: string) => invoke<Book>("load_book", { id }),
  setProgress: (id: string, progress: Progress) => invoke<void>("update_entry", { id, progress }),
  removeBook: (id: string) => invoke<void>("remove_book", { id }),
  getSettings: () => invoke<Partial<Settings>>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  defaultDir: () => invoke<string>("default_dir"),
  scanDir: (path: string) => invoke<DirNode>("scan_dir", { path }),
  listFonts: () => invoke<string[]>("list_fonts"),
  appVersion: () => invoke<string>("app_info"),
  checkUpdate: () => invoke<UpdateInfo | null>("check_update"),
  applyUpdate: () => invoke<{ version: string; mode: "installed" | "launched" | "opened" }>("apply_update"),
  restartApp: () => invoke<void>("restart_app"),
  exitApp: () => invoke<void>("exit_app"),
  setLang: (lang: string) => invoke<void>("set_lang", { lang }),
};
