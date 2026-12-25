# Yêu cầu

Mỗi yêu cầu có một mã cố định, dùng lại trong [kiểm thử](TESTING.md) và [nhật ký thay đổi](../CHANGELOG.md). Yêu cầu mới lấy số tiếp theo. Yêu cầu bỏ đi thì ghi "đã bỏ" ở đầu câu, không dùng lại số.

Một yêu cầu tốt nói người dùng làm được gì và thấy gì, không nói mã viết thế nào.

## Chức năng

| Mã | Yêu cầu | Từ bản |
|---|---|---|
| R01 | Mở được sách EPUB, PDF, FB2 (cả `.fb2.zip`, `.fbz`), MOBI (cả `.prc`, `.azw`), TXT và RTF, từ hộp thoại, từ cột trái hoặc bằng cách kéo thả vào cửa sổ | 0.1.2 |
| R02 | Chọn một thư mục, cột trái hiện cây thư mục chỉ gồm sách và những thư mục có sách; quét lại được. Lần đầu là thư mục Documents | 0.1.2 |
| R03 | Thấy sách mở gần đây kèm phần trăm đã đọc. Mở ứng dụng là cuốn đọc gần nhất hiện lại đúng đoạn đang đọc | 0.1.2 |
| R04 | Bỏ một cuốn khỏi danh sách đang đọc mà file sách vẫn còn | 0.1.2 |
| R05 | Đọc theo chương, có mục lục ở cột phải, sang chương trước hoặc sau được | 0.1.2 |
| R06 | Sách không có mục lục vẫn được chia chương: theo tiêu đề, không có tiêu đề thì theo độ dài hoặc nhóm trang | 0.1.2 |
| R07 | File TXT hiện đúng chữ dù dùng bảng mã cũ, và các dòng bị ngắt cứng được nối lại thành đoạn | 0.1.2 |
| R08 | Tìm trong sách, không phân biệt dấu và chữ hoa, bấm vào kết quả là tới đúng đoạn | 0.1.2 |
| R09 | Chỉnh cỡ chữ, giãn dòng, độ rộng, phông, căn lề và nền Tự động/Sáng/Giấy/Tối. Thấy kết quả ngay và vẫn ở đúng đoạn đang đọc | 0.1.2 |
| R10 | Làm được các việc hay dùng bằng bàn phím: đổi chương, cỡ chữ, mở file, tìm, mục lục, ẩn cột trái, toàn màn hình | 0.1.2 |
| R11 | Chọn đọc từng chương hoặc cuộn liền sang chương sau | 0.1.5 |
| R12 | Biết khi có bản mới, và chỉ cài khi bấm nút. Tắt được việc tự kiểm tra | 0.1.6 |
| R13 | Dùng được bằng tiếng Việt và tiếng Anh. Lần đầu theo ngôn ngữ của máy; người dùng từ trước bản này giữ tiếng Việt | 0.2.0 |
| R14 | Cài được trên Ubuntu/Debian và Windows, phím tắt và nút cửa sổ theo thói quen của từng hệ | 0.2.0 |
| R15 | Biểu tượng nhìn như một tờ tài liệu công việc, phân biệt được với các ứng dụng khác trong menu | 0.2.1 |

## Ràng buộc

| Mã | Ràng buộc |
|---|---|
| C01 | Cập nhật không được làm mất tiến độ đọc, danh sách sách hay thiết lập của người dùng |
| C02 | Khóa, mật khẩu và mã truy cập không bao giờ nằm trong kho mã |
| C03 | Ứng dụng chỉ kết nối tới: `api.github.com` và `github.com` để tìm và tải bản mới. GitHub chuyển việc tải gói sang máy chủ file của họ (`githubusercontent.com`) |
| C04 | File sách gốc không bao giờ bị sửa. Trang giao diện chỉ đọc được file có phần mở rộng của sách |
| C05 | Chữ trong sách chỉ là chữ: sách không chạy được mã và không tải được gì từ mạng |

## Giới hạn đã biết

- PDF scan (không có lớp chữ) chưa đọc được. PDF nhiều cột có thể bị ghép sai thứ tự dòng.
- MOBI/AZW có DRM, AZW3 (KF8) và KFX chưa đọc được. Hình ảnh trong sách chưa hiển thị.
- RTF dùng phông tiếng Việt cũ (TCVN3/.VnTime, VNI) ra sai dấu.
- Gói cho Windows chưa ký số nên hệ điều hành sẽ cảnh báo ở lần cài đầu.
- Không còn gói cho macOS từ sau bản 0.2.2. Mã riêng cho macOS vẫn để lại nhưng không ai kiểm.
- Nếu `settings.json` hoặc `library.json` bị hỏng, ứng dụng bắt đầu lại từ đầu và để bản hỏng bên cạnh với đuôi `.broken`; chưa có màn hình để khôi phục.
