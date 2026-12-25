# Ngôn ngữ thiết kế

Reader trông như Claude desktop: cột trái là "phiên làm việc", giữa là nội dung, dưới cùng là ô nhập như khung chat. Người ngoài nhìn vào không thấy đây là trình đọc sách, và đó là chủ ý.

Mọi chỗ ghép từ cùng một bộ mảnh. Cần phần mới thì dùng lại mảnh có sẵn, đừng vẽ kiểu riêng.

## Nguyên tắc

1. **Cho thấy, đừng chỉ gọi tên.** Một lựa chọn phải cho người dùng thấy nó làm gì: hình vẽ, ví dụ thật hoặc chạy thử tại chỗ.
2. **Kết quả ở trên, cách chỉnh ở dưới.** Giá trị hiện tại luôn đọc được trên đầu thẻ, kể cả khi thẻ đang gập.
3. **Một thao tác là xong.** Có nút chọn nhanh cho các giá trị hay dùng; thước kéo chỉ để chỉnh lẻ.
4. **Màu nhấn chỉ dùng cho thứ đang chọn hoặc việc chính.** Mỗi màn có nhiều nhất một nút màu nhấn lớn.
5. **Giải thích một câu, bằng từ thường ngày.** Nói điều người dùng nhận được, không nói cách máy làm.
6. **Đưa chuột vào phải có phản hồi.** Nút và dòng đổi nền khi đưa chuột vào, thứ đang chọn có nền đậm hơn.
7. **Không làm mất chỗ đang đọc.** Đổi cỡ chữ, ẩn cột, đổi kiểu cuộn xong thì đoạn đang đọc vẫn ở trước mắt.

## Chọn mảnh nào

Dựng bằng `el()` và `setIcon()` trong `src/dom.ts`, kiểu nằm trong `src/styles.css`.

| Cần | Dùng | Lớp |
|---|---|---|
| Việc trong thanh trên và đầu cột | Nút vuông chỉ có biểu tượng, kèm `title` | `.ib` |
| Việc chính ở cột trái | Dòng có biểu tượng, tên và phím tắt hiện khi đưa chuột vào | `.nav-item` |
| Một cuốn sách, một file | Dòng 32px: tên, đuôi file, phần trăm; đang mở thì thêm `cur` | `.sess` |
| Một thư mục | Dòng có mũi tên xoay | `.tree-dir` |
| Chọn một trong vài giá trị | Dãy nút nhỏ, cái đang chọn đảo màu | `.seg`, `.seg.on` |
| Một con số theo nấc | Nút trừ, giá trị, nút cộng | `.stepper` |
| Một dòng trong bảng Aa | Tên bên trái, nút bên phải | `.row` |
| Hai trang trong cột phải | Dãy tab | `.tabs` |
| Kết quả tìm kiếm | Tên chương đậm, câu chứa từ tìm bên dưới | `.hit` |
| Việc nên biết mà không cần trả lời | Dòng chữ nổi, tự mất sau 2,8 giây | `toast()` |
| Việc cần người dùng quyết | Thẻ ở cuối cột trái, không chặn việc đọc | `#update` |
| Đang chờ | Chấm tròn và chữ lấp lánh | `.thinking` |
| Chưa có gì để hiện | Một câu nói phải làm gì tiếp | `.empty`, `.welcome` |

## Số đo

- Bo góc: ô nhập và bảng Aa 14, thẻ cập nhật 12, dòng và nút vuông 8, nút nhỏ 7.
- Thanh trên 44px, nút vuông 30px, dòng sách 32px. Vùng đọc rộng 720px, chỉnh được từ 480 tới 1200.
- Chữ: giao diện 13–14px, ghi chú 12–12,5px, chữ đọc 17px, chỉnh được từ 12 tới 32.
- Chuyển động 120–200 ms.

## Màu

Ba bộ màu: sáng, giấy (`sepia`), tối. "Tự động" theo hệ điều hành. Mã chỉ gọi theo vai trò, không viết mã màu riêng. Hai ngoại lệ có sẵn: chấm cam của thẻ cập nhật và nền đỏ của nút đóng.

| Vai trò | Dùng cho | Biến |
|---|---|---|
| Nền chính, nền cột | Vùng đọc; cột trái | `--bg-main`, `--bg-side` |
| Đưa chuột vào, đang chọn | Dòng và nút | `--hover`, `--active` |
| Chữ, chữ phụ, chữ mờ | Nội dung giao diện | `--text`, `--text-2`, `--muted` |
| Chữ đọc | Nội dung sách | `--read-text` |
| Viền | Ngăn cột, viền nút | `--border` |
| Nhấn | Khung hiện ra khi kéo file vào | `--accent` |
| Sáng lên | Đoạn vừa tới từ kết quả tìm | `--flash` |

Thêm màu mới thì thêm vào cả ba bộ, và cả khối `prefers-color-scheme` của "Tự động".

## Lời viết

- Nút là một động từ: "Lưu", "Mở thử". Không dùng "OK".
- Hỏi thì trả lời được bằng nút ngay dưới.
- Báo lỗi nói chuyện gì xảy ra và làm gì tiếp: "Chưa tải được, bấm để thử lại".
- Không đổ lỗi cho người dùng, không dùng thuật ngữ.

## Trước khi xong

- [ ] Xem ở một màu tối và một màu sáng, bằng mọi ngôn ngữ phải có đủ.
- [ ] Tên dài không bị tràn; danh sách dài cuộn được mà nút vẫn thấy.
- [ ] Đoạn đang đọc vẫn ở chỗ cũ sau khi đổi thiết lập hay ẩn cột.
- [ ] Trình đọc màn hình gọi đúng tên và giá trị của từng thứ bấm được.
