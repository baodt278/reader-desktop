# Kiến trúc

Cửa sổ là một trang web viết bằng TypeScript. Việc cần tới máy tính (đọc file, mạng, lưu trữ) nằm ở phần Rust. Hai bên chỉ nói chuyện qua các lệnh trong `src/api.ts`.

Mọi định dạng đều được đổi thành cùng một dạng (`Book`: chương, khối, đoạn chữ đậm/nghiêng) rồi mới hiện, nên phần giao diện không biết sách vốn là EPUB hay TXT. Rust đọc mọi định dạng trừ PDF; PDF do trang đọc bằng pdf.js rồi gửi kết quả sang Rust để lưu.

| File | Việc |
|---|---|
| `src/main.ts` | Giao diện: cột trái, vùng đọc, cuộn, bảng Aa, thẻ cập nhật |
| `src/dom.ts` | Khung cửa sổ, dựng phần tử, đặt biểu tượng. File duy nhất ghi HTML |
| `src/text.ts` | Phép tính thuần, có test: đếm chữ, phần trăm đã đọc, tìm kiếm |
| `src/pdf.ts` | PDF: chữ → dòng → đoạn → chương. Bỏ đầu trang, chân trang lặp lại và số trang; chia chương theo mục lục PDF, theo tiêu đề, hoặc theo nhóm 10 trang |
| `src/i18n.ts` | Hai ngôn ngữ. Đổi ngôn ngữ thì trang tải lại |
| `src/api.ts`, `src/types.ts` | Nơi duy nhất gọi sang Rust, và kiểu dữ liệu chung |
| `src/icons.ts`, `src/styles.css`, `src/platform.ts` | Biểu tượng, giao diện, khác biệt của macOS |
| `src/devmock.ts` | Phần Rust giả để xem giao diện trong trình duyệt. Không có trong bản đóng gói |
| `src-tauri/src/lib.rs` | Các lệnh, lưu thư viện, tiến độ và thiết lập dạng JSON |
| `src-tauri/src/epub.rs` | EPUB 2/3: container → OPF → spine, mục lục nav hoặc NCX, tách chương theo anchor |
| `src-tauri/src/fb2.rs` | FictionBook 2: mỗi `<section>` có tiêu đề là một chương, phần chú thích thành chương riêng |
| `src-tauri/src/mobi.rs` | MOBI/PRC: giải nén PalmDOC và HUFF/CDIC, mục lục lấy từ liên kết `filepos` |
| `src-tauri/src/txt.rs`, `src-tauri/src/rtf.rs` | Văn bản thuần; RTF với đậm, nghiêng, outline level |
| `src-tauri/src/textbook.rs` | Nhận ra tiêu đề chương, chia chương, đoán bảng mã |
| `src-tauri/src/scan.rs` | Tìm sách trong thư mục; danh sách phần mở rộng của sách |
| `src-tauri/src/update.rs` | Tìm, tải, kiểm và cài bản mới |
| `src-tauri/src/lang.rs` | Ngôn ngữ của thông báo từ phần Rust, trang báo sang bằng `set_lang` |
| `src-tauri/tauri.macos.conf.json` | Trên macOS dùng thanh tiêu đề gốc thay cho nút cửa sổ tự vẽ |

## Dữ liệu trên máy

Thư mục dữ liệu của ứng dụng (trên Linux là `~/.local/share/dev.local.reader/`):

- `settings.json`: thiết lập, tên khóa theo `Settings` trong `src/types.ts`.
- `library.json`: danh sách sách và chỗ đang đọc.
- `books/<mã>.json`: bản đã phân tích của từng cuốn. Mã tính từ đường dẫn file (`book_id`).

## Quy tắc

1. **Không đổi `identifier`, tên khóa trong `Settings`, cách tính `book_id`.** Chúng đang nằm trên máy người dùng.
2. **Lệnh Rust nào cũng coi dữ liệu nhận vào là của người lạ.** `read_file` chỉ đọc file có phần mở rộng của sách. Lệnh mới nhận đường dẫn thì cũng phải tự giới hạn.
3. **Mở thêm nơi kết nối thì ghi vào `docs/REQUIREMENTS.md`** (C03). `tools/check_app.py` so mã với tài liệu.
4. **Lệnh chạy lâu là `async` và làm việc trong `spawn_blocking`**, nếu không cửa sổ sẽ đứng.
5. **`csp` chỉ cho những thứ đi kèm ứng dụng:** mã, worker của pdf.js, phông và CSS từ `'self'`; kết nối chỉ tới phần Rust (`ipc:`). Không có ảnh, không có mã dựng từ chuỗi, không có `style="…"` trong HTML.

## Thêm một định dạng

1. Một file như `src-tauri/src/txt.rs` có hàm `parse(path)` trả về `Book`, kèm test.
2. Một dòng trong `parse_book` ở `src-tauri/src/lib.rs`.
3. Phần mở rộng ở `is_book` trong `src-tauri/src/scan.rs` và ở `src/text.ts`.
4. Kiểu `format` trong `src/types.ts`, và hai README.
