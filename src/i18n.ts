// Ngôn ngữ giao diện. Khoá là câu tiếng Việt gốc, nên code vẫn dễ đọc; bản tiếng Anh tra trong EN.
// Biến trong câu viết dạng {ten}, truyền qua tham số vars.

export type Lang = "vi" | "en";

let lang: Lang = "vi";

export const setLang = (l: Lang) => {
  lang = l;
  document.documentElement.lang = l;
};
export const getLang = () => lang;

/** Ngôn ngữ đoán theo hệ thống, dùng cho lần chạy đầu tiên. */
export const systemLang = (): Lang => (navigator.language?.toLowerCase().startsWith("vi") ? "vi" : "en");

const EN: Record<string, string> = {
  // khung chính
  "Ẩn sidebar ({k}+B)": "Hide sidebar ({k}+B)",
  "Hiện sidebar ({k}+B)": "Show sidebar ({k}+B)",
  "Chương trước (←)": "Previous chapter (←)",
  "Chương sau (→)": "Next chapter (→)",
  "Mở file": "Open file",
  "Mở thư mục": "Open folder",
  "Tìm trong sách": "Search in book",
  "Mục lục": "Contents",
  "Đang đọc": "Reading",
  "Quét lại thư mục": "Rescan folder",
  "Cài đặt chữ": "Text settings",
  "Mục lục (T)": "Contents (T)",
  "Tìm trong sách…": "Search in book…",
  "Tìm kiếm": "Search",
  "Toàn màn hình (F11)": "Full screen (F11)",
  "Thả file sách (EPUB, PDF, FB2, MOBI, TXT, RTF) để mở": "Drop a book (EPUB, PDF, FB2, MOBI, TXT, RTF) to open it",
  // mở sách
  "Chỉ mở được EPUB, PDF, FB2, MOBI, TXT và RTF": "Only EPUB, PDF, FB2, MOBI, TXT and RTF files can be opened",
  "Đang mở…": "Opening…",
  "Đang đọc PDF… {d}/{n} trang": "Reading PDF… page {d}/{n}",
  "Sách": "Books",
  "Bỏ khỏi danh sách": "Remove from list",
  "Chưa chọn thư mục": "No folder selected",
  "Không có file sách nào trong thư mục này.": "No books in this folder.",
  "Chọn một cuốn sách ở cột bên trái, mở file bằng {k}+O, hoặc kéo thả file sách vào đây.":
    "Pick a book on the left, open a file with {k}+O, or drop a book here.",
  "Đọc tiếp: ": "Continue: ",
  "Hết sách": "The end",
  "← Chương trước": "← Previous chapter",
  "Chương sau →": "Next chapter →",
  "Chưa mở sách": "No book open",
  "Chưa mở sách.": "No book open.",
  "Gõ từ khóa vào ô tìm kiếm phía dưới rồi bấm Enter. Không phân biệt dấu.":
    "Type in the search box below and press Enter. Accents are ignored.",
  "{n} kết quả cho “{q}”": "{n} results for “{q}”",
  "Không tìm thấy “{q}”": "No results for “{q}”",
  "Đã quét lại thư mục": "Folder rescanned",
  // bảng Aa
  "Literata (có chân)": "Literata (serif)",
  "Có sẵn trong Reader": "Bundled with Reader",
  "Đã cài trên máy": "Installed on this computer",
  "{f} (không tìm thấy)": "{f} (not found)",
  "Cỡ chữ": "Font size",
  "Giãn dòng": "Line height",
  "Độ rộng": "Width",
  "Phông đọc": "Reading font",
  "Phông giao diện": "Interface font",
  "Chuyển chương": "Chapters",
  "Từng chương": "One at a time",
  "Cuộn liền": "Continuous",
  "Căn lề": "Alignment",
  "Trái": "Left",
  "Đều hai bên": "Justified",
  "Nền": "Theme",
  "Tự động": "Auto",
  "Sáng": "Light",
  "Giấy": "Paper",
  "Tối": "Dark",
  "Ngôn ngữ": "Language",
  "Cập nhật": "Updates",
  "Cập nhật · {v}": "Updates · {v}",
  "Tự kiểm tra": "Auto-check",
  "Kiểm tra ngay": "Check now",
  "Khôi phục mặc định": "Reset to defaults",
  // cập nhật
  "Đang kiểm tra bản mới…": "Checking for updates…",
  "Đang dùng bản mới nhất": "You're on the latest version",
  "Có bản mới {v}": "Version {v} is available",
  "Đang dùng {v}": "Current {v}",
  "Để sau": "Later",
  "Cập nhật ngay": "Update",
  "Đang tải và cài {v}…": "Downloading and installing {v}…",
  "Ubuntu sẽ hỏi mật khẩu để cài.": "You'll be asked for your password.",
  "Bộ cài sẽ mở ra, Reader sẽ tự đóng.": "The installer will open and Reader will close.",
  "File .dmg sẽ mở ra trong Finder.": "The .dmg will open in Finder.",
  "Đã cài bản {v}": "Version {v} installed",
  "Mở lại để dùng bản mới": "Restart to use it",
  "Đã mở file cài {v}": "Opened installer for {v}",
  "Thoát Reader, kéo Reader vào Applications (thay bản cũ) rồi mở lại.":
    "Quit Reader, drag Reader into Applications (replace the old one), then open it again.",
  "Thoát Reader": "Quit Reader",
  // PDF
  "PDF không có lớp chữ (có thể là bản scan), chưa đọc được.": "This PDF has no text layer (probably a scan) and can't be read yet.",
  "Mở đầu": "Front matter",
  "Chương {n}": "Chapter {n}",
  "Trang {a}–{b}": "Pages {a}–{b}",
  "Trang {n}": "Page {n}",
};

export function tr(vi: string, vars?: Record<string, string | number>): string {
  let s = lang === "en" ? (EN[vi] ?? vi) : vi;
  if (vars) s = s.replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k] ?? ""));
  return s;
}
