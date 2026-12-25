export interface Span { t: string; b?: boolean; i?: boolean }
export interface Block { k: "h" | "p" | "li" | "q" | "pre"; l?: number; s: Span[] }
export interface Chapter { title: string; blocks: Block[] }
export interface Book {
  id: string;
  title: string;
  author: string;
  format: "epub" | "pdf" | "fb2" | "mobi" | "txt" | "rtf";
  path: string;
  chapters: Chapter[];
}
export interface Progress {
  chapter: number;
  /** index of the first block visible on the screen */
  block: number;
  pct?: number;
}
export interface LibEntry {
  id: string;
  title: string;
  author: string;
  format: string;
  path: string;
  alias: string;
  added: number;
  opened: number;
  progress: Progress | null;
}
export type Theme = "auto" | "light" | "sepia" | "dark";
export interface Settings {
  folder: string;
  fontSize: number;
  lineHeight: number;
  width: number;
  /** font family of the text */
  font: string;
  /** font family of the interface */
  uiFont: string;
  align: "left" | "justify";
  /** chapter: one chapter at a time, with previous/next buttons; continuous: scrolling goes on into the next chapter */
  scroll: "chapter" | "continuous";
  theme: Theme;
  sidebar: boolean;
  toc: boolean;
  /** language of the interface */
  lang: "vi" | "en";
  /** look for new versions on GitHub (at most once a day) */
  autoUpdate: boolean;
  /** when that was last done (ms) */
  lastUpdateCheck: number;
  /** the folders open in the tree */
  expanded: string[];
}
export interface FileNode { name: string; path: string; size: number; mtime: number }
export interface DirNode { name: string; path: string; dirs: DirNode[]; files: FileNode[] }

export interface UpdateInfo {
  version: string;
  current: string;
  notes: string;
  page: string;
  size: number;
}
