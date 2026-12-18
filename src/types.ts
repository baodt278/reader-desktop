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
  /** chỉ số khối đầu tiên đang thấy trên màn hình */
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
  /** họ phông cho phần đọc */
  font: string;
  /** họ phông cho giao diện */
  uiFont: string;
  align: "left" | "justify";
  /** chapter: mỗi lần một chương, có nút chương trước/sau; continuous: cuộn liền sang chương kế */
  scroll: "chapter" | "continuous";
  theme: Theme;
  sidebar: boolean;
  toc: boolean;
  /** ngôn ngữ giao diện */
  lang: "vi" | "en";
  /** tự kiểm tra bản mới trên GitHub (tối đa 1 lần/ngày) */
  autoUpdate: boolean;
  /** thời điểm kiểm tra gần nhất (ms) */
  lastUpdateCheck: number;
  /** các thư mục đang được mở rộng trong cây */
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
