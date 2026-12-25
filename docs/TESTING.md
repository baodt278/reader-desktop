# Kiểm thử

## Tự động

`./check.sh` chạy tất cả. GitHub chạy lại mỗi lần đẩy mã lên; trên Windows và macOS thì chạy test của trang và của Rust.

| Test | Yêu cầu |
|---|---|
| `check_docs.py` | tài liệu khớp với nhau và với mã |
| `check_code.py` | R13: tên và ghi chú tiếng Anh, chữ đủ hai ngôn ngữ |
| `check_files.py` | C02: không có khóa, mật khẩu, gói nén hay file quá lớn |
| `check_app.py` | C03, C05, số phiên bản, `csp`, lệnh khớp hai bên |
| `text.test.ts` | R01, R03, R08: phần mở rộng của sách, phần trăm đã đọc, tìm không phân biệt dấu |
| `i18n.test.ts` | R13 |
| Test trong `lib.rs` | C04: `read_file` chỉ đọc file sách. C01: mã của sách không đổi |
| Test trong `scan.rs` | R02: chỉ giữ sách và thư mục có sách |
| Test trong `epub.rs`, `fb2.rs`, `mobi.rs`, `rtf.rs` | R01, R05 |
| Test trong `textbook.rs`, `txt.rs` | R06, R07: nhận ra tiêu đề chương, nối dòng bị ngắt cứng |
| Test trong `update.rs` | R12: chỉ nhận bản mới hơn, đúng kho, có mã kiểm |

`cargo test --lib update -- --ignored` tải thử gói thật từ GitHub và so mã SHA-256 (cần mạng, không cài gì).

## Thử tận tay

Trước mỗi bản phát hành, đi hết bảng này trên Ubuntu; trên Windows và macOS thì ít nhất T01, T02, T08, T09 và T10.

| Mã | Các bước | Kết quả đúng | Yêu cầu |
|---|---|---|---|
| T01 | Mở một EPUB, một PDF có chữ, một FB2, một MOBI, một TXT, một RTF: có cái bằng hộp thoại, có cái kéo thả. Kéo thử một file `.docx` | Sách hiện đúng chữ, đậm nghiêng còn nguyên; `.docx` bị từ chối bằng một câu dễ hiểu | R01 |
| T02 | Bấm "Mở thư mục", chọn thư mục có sách và ảnh; thêm một cuốn vào đó rồi bấm nút quét lại | Chỉ hiện sách và thư mục có sách; cuốn mới xuất hiện | R02 |
| T03 | Cuộn tới giữa một chương, đóng cửa sổ, mở lại. Làm lại ba lần | Hiện lại đúng đoạn đó, không lùi dần | R03 |
| T04 | Đưa chuột vào một cuốn ở "Đang đọc", bấm dấu × | Cuốn đó biến mất khỏi danh sách, file vẫn còn trong thư mục | R04 |
| T05 | Mở mục lục, bấm một chương ở giữa; bấm nút chương sau ở cuối chương; bấm ← và → | Tới đúng chương, mục lục tô đúng chương đang đọc | R05, R10 |
| T06 | Mở một PDF không có mục lục, một TXT có dòng "Chương 2", một TXT mã Windows-1258 bị ngắt dòng cứng | Chia chương hợp lý, đủ dấu, đoạn văn liền nhau | R06, R07 |
| T07 | Bấm Ctrl+F, gõ một từ không dấu có trong sách, Enter, bấm một kết quả | Có kết quả; tới đúng đoạn và đoạn đó sáng lên một chút | R08 |
| T08 | Trong bảng Aa đổi lần lượt từng mục, cả bốn nền; chọn "Cuộn liền" rồi cuộn qua hai chương; bấm "Khôi phục mặc định" | Thấy ngay kết quả, vẫn ở đoạn đang đọc; mở lại ứng dụng vẫn còn | R09, R11 |
| T09 | Đổi sang English rồi đổi lại, xem mọi chỗ, cả bảng Aa và một câu báo lỗi (mở file hỏng) | Chữ đổi hết, không lẫn, không bị cắt | R13 |
| T10 | Kéo cửa sổ, nhấp đúp thanh trên, thu nhỏ, phóng to, F11, Ctrl+B, đóng (trên macOS dùng ⌘) | Như mọi ứng dụng khác của hệ điều hành | R10, R14 |
| T11 | Cài bản trước, đọc dở một cuốn, đổi vài thiết lập, bấm "Kiểm tra ngay" rồi "Cập nhật ngay" | Lên bản mới; danh sách, chỗ đang đọc và thiết lập còn nguyên | R12, C01 |
| T12 | Trong trình duyệt mở `http://localhost:1430/?demo&update` và `?demo&update=fail` | Thẻ báo bản mới, trạng thái đang cài, và câu báo khi bấm Huỷ | R12 |
| T13 | Cài xong, tìm ứng dụng trong menu và trên thanh tác vụ, ở nền sáng và nền tối | Thấy biểu tượng tờ tài liệu, rõ cả ở cỡ nhỏ | R15 |

## Chưa thử được

- Bản Windows và macOS chưa có người đi hết bảng trên máy thật; mới chỉ biết GitHub đóng gói được.
- `csp` đã thử với trình duyệt Chrome và với WebKitGTK trên Ubuntu (mở một PDF thật), chưa thử trên WebView2 của Windows và WKWebView của macOS.
- Sau khi có `csp`, chưa có ai nhìn tận mắt cửa sổ thật trên Ubuntu; giao diện mới được so từng điểm ảnh trong Chrome.
- Chưa đọc thử PDF tiếng Trung, Nhật, Hàn không nhúng phông.
