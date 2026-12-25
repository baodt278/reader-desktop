# Bài học

Lỗi nào mất công tìm thì ghi một dòng. Lặp lại lần hai thì viết thành kiểm tra tự động rồi ghi ở cột cuối.

| Chuyện gì xảy ra | Vì sao | Lần sau | Máy kiểm bằng |
|---|---|---|---|
| Mỗi lần mở lại sách, chỗ đang đọc lùi một đoạn | Lúc cuộn tới thì đoạn văn cách mép trên 24px, lúc đo lại dùng ngưỡng nhỏ hơn nên đoạn liền trước bị tính là đang đọc | Hai con số này phải đi cùng nhau (`scrollToBlock` và `topPos`) | |
| Mở lại sách thì lệch chỗ đang đọc | Phông tải xong sau khi đã cuộn làm chữ phía trên dài ra | Chờ `document.fonts.ready` rồi mới cuộn | |
| Đoạn đầu chương của PDF dính vào chương trước | Lề trái lấy theo trung vị; truyện nhiều lời thoại thì đa số dòng là dòng thụt đầu đoạn | Lề trái lấy ở mốc 10% nhỏ nhất, và luôn ngắt đoạn ở trang đầu chương | |
| Chữ trong ứng dụng nét cứng hơn trong Chrome | WebKitGTK lấy cách chỉnh nét theo GNOME | `soften_fonts` đặt mức "slight" cho riêng ứng dụng | |
| Cài bản mới bằng apt báo không đọc được file | apt đọc file bằng người dùng `_apt` | Thư mục tạm 0755, file 0644 | |
| Bản phát hành đã có mà người dùng chưa cập nhật được | GitHub tạo bản phát hành trước khi gói được đính kèm | Đóng gói xong hết mới tạo bản phát hành; chưa thấy gói thì coi như chưa có bản mới | test trong `update.rs` |
| Tưởng `style="…"` trong HTML vẫn chạy | `csp` chặn nó, và chỉ báo trong console | Đặt lớp CSS, hoặc gán qua `el.style` | |
| Báo "xong" rồi người dùng vẫn gặp lỗi | Chỉ thử trên bản sạch, người dùng đang có dữ liệu cũ | Luôn thử cả cài mới và cài đè lên bản trước | |
