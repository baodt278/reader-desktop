# Reader

Trình đọc sách cho Linux, Windows và macOS: Tauri 2, Rust và TypeScript không khung, giao diện mô phỏng Claude desktop. Hướng dẫn cho AI làm việc trong kho này; chỉ ghi điều máy không tự kiểm được, giữ dưới 60 dòng.

## Lệnh

- Mọi kiểm tra: `./check.sh`. GitHub chạy đúng lệnh này. Tìm lỗ hổng thư viện: `./check.sh --audit`
- Chạy thử: `npm run tauri dev`. Xem giao diện trong trình duyệt với dữ liệu mẫu: `npm run dev`, mở `http://localhost:1430/?demo`
- Thử bộ đọc với một file: `cd src-tauri && cargo run --example dump -- sach.epub`
- Đổi số phiên bản: `python3 tools/set_version.py 0.3.0`

## Đọc trước khi làm

- `docs/REQUIREMENTS.md`: ứng dụng phải làm được gì
- `docs/ARCHITECTURE.md`: mã nào nằm ở đâu
- `docs/CODE_STYLE.md`: đặt tên, ghi chú, chữ hai ngôn ngữ
- `docs/DESIGN.md`: nguyên tắc giao diện, các mảnh có sẵn
- `docs/LESSONS.md`: lỗi đã gặp, đừng lặp lại

## Cách làm

1. Yêu cầu mới: thêm dòng `R…` trước, rồi mới viết mã. Chỗ nào người dùng chưa nói mà có nhiều cách hiểu thì hỏi.
2. Mỗi thay đổi một nhánh tách từ `main`. Phép tính đặt ở `src/text.ts` hoặc hàm Rust thuần, có test.
3. Chữ cho người dùng luôn viết cả hai, tiếng Anh trước: `tr("English", "Tiếng Việt")`. Trong Rust, câu có biến thì dùng `trf!`.
4. Phần tử dựng bằng `el()`, biểu tượng đặt bằng `setIcon()`. Chữ từ sách, tên file và thiết lập không bao giờ đi vào HTML; chỉ `src/dom.ts` được ghi HTML.
5. Không viết `style="…"` trong HTML: `csp` chặn. Đặt lớp trong `src/styles.css`, hoặc gán `el.style.…`.
6. Sửa lỗi: tìm ra nguyên nhân, viết test đỏ làm lỗi hiện lại, rồi mới sửa.
7. Kiểm tra báo lỗi thì sửa mã, không tắt kiểm tra, không nới `csp` cho qua.
8. Đổi giao diện thì xem tận mắt ở nền sáng và nền tối, cả hai thứ tiếng (`?demo&theme=dark&lang=en`).
9. Báo xong thì nói kết quả thật, kể cả phần chưa thử (thường là Windows và macOS). Cập nhật `CHANGELOG.md`, `docs/TESTING.md`, `README.md` và `README.en.md` cùng lúc với mã.

## Không được đổi

`identifier` (`dev.local.reader`), tên khóa trong `Settings`, cách tính mã sách trong `book_id` và đuôi tên gói cài. Chúng đang nằm trên máy người dùng: đổi là mất tiến độ đọc hoặc hết tự cập nhật.

## Phải hỏi trước

Phát hành, đẩy lên nơi công khai, xóa thứ mình không tạo ra, thêm quyền trong `src-tauri/capabilities/`, thêm nơi ứng dụng gửi dữ liệu tới, bỏ một yêu cầu.

## Nói chuyện với người dùng

Ngắn, từ thường ngày, kết quả trước. Tên file và thuật ngữ chỉ nói khi cần.
