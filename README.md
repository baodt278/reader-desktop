# Reader

[English](README.en.md) · Tiếng Việt

Muốn đọc truyện trong giờ làm, nhưng nhìn vào thì trông như đang làm việc với Claude.

Reader là trình đọc sách (EPUB, PDF, FB2, MOBI, TXT, RTF) cho Linux, Windows và macOS, giao diện mô phỏng Claude desktop: cột trái là "phiên làm việc", giữa là nội dung, dưới cùng là ô nhập như khung chat. Giao diện có tiếng Việt và tiếng Anh. Viết bằng Tauri 2 (Rust + webview có sẵn của hệ điều hành) và TypeScript thuần, file cài chỉ khoảng 4–10 MB.

![Reader, nền sáng, có mục lục](docs/screenshot-light.png)

![Reader, nền tối](docs/screenshot-dark.png)

## Cài đặt

Tải ở trang [Releases](https://github.com/baodt278/reader-desktop/releases):

| Hệ điều hành | File | Ghi chú |
|---|---|---|
| Ubuntu 22.04+, Debian 12 (amd64) | `Reader_<phiên bản>_amd64.deb` | `sudo apt install ./Reader_0.2.0_amd64.deb`, rồi mở "Reader" trong menu hoặc chạy `reader` |
| Windows 10/11 (x64) | `Reader_<phiên bản>_x64-setup.exe` | Chưa ký số: SmartScreen sẽ cảnh báo, bấm **More info → Run anyway**. Cài cho người dùng hiện tại, không cần quyền admin |
| macOS 10.15+ (Intel và Apple Silicon) | `Reader_<phiên bản>_universal.dmg` | Chưa ký số: kéo Reader vào Applications, lần đầu **chuột phải → Open** (hoặc `xattr -dr com.apple.quarantine /Applications/Reader.app`) |

Bản Windows và macOS được build tự động trên GitHub Actions nhưng chưa được thử nhiều trên máy thật; gặp lỗi thì mở issue.

## Tính năng

- **Thư mục sách:** mặc định là thư mục Documents của hệ điều hành. Cột trái hiện cây thư mục, chỉ gồm các file sách (`.epub`, `.pdf`, `.fb2`, `.fb2.zip`, `.fbz`, `.mobi`, `.prc`, `.azw`, `.txt`, `.rtf`). Đổi thư mục bằng "Mở thư mục", quét lại bằng nút ↻.
- **Đang đọc:** danh sách sách mở gần đây kèm % đã đọc. Khi mở app, cuốn đọc gần nhất tự mở lại đúng đoạn đang đọc.
- **Đọc theo chương**, có mục lục ở panel phải (phím `T`). Bảng Aa → "Chuyển chương" chọn **Từng chương** (mặc định, có nút chương trước/sau ở cuối chương) hoặc **Cuộn liền** (cuộn hết chương là sang luôn chương sau, kéo lên là về chương trước). Phím ←/→ nhảy chương ở cả hai chế độ. Với TXT/RTF không có mục lục, app tự nhận các dòng kiểu "Chương 12", "Quyển II", "Lời mở đầu"; nếu không có thì chia thành phần ~15.000 ký tự.
- **TXT:** tự đoán bảng mã (UTF-8, UTF-16, Windows-1258…) và tự ghép các dòng bị ngắt cứng thành đoạn.
- **Tìm trong sách**, không phân biệt dấu (Ctrl+F).
- **Tự cập nhật:** mỗi ngày app hỏi GitHub Releases một lần (tắt được ở bảng Aa → "Cập nhật", hoặc bấm "Kiểm tra ngay"). Có bản mới thì cột trái hiện thẻ "Có bản mới", bấm **Cập nhật**: app tải gói `.deb`, đối chiếu mã SHA-256 GitHub công bố, rồi cài: Linux qua `pkexec apt-get install` (hệ thống hỏi mật khẩu), Windows mở bộ cài và tự đóng Reader, macOS mở file `.dmg` để kéo vào Applications. Không bao giờ tự cài khi chưa bấm.
- **Ngôn ngữ:** tiếng Việt hoặc tiếng Anh (bảng Aa → "Ngôn ngữ / Language"). Lần chạy đầu theo ngôn ngữ của hệ điều hành.
- **Cài đặt chữ** (nút Aa): kiểu chuyển chương, cỡ chữ, giãn dòng, độ rộng cột, phông có chân/không chân, căn lề, nền Tự động/Sáng/Giấy/Tối. Khi đổi cài đặt, app giữ nguyên đoạn đang đọc.

## Phím tắt

Trên macOS dùng ⌘ thay cho Ctrl.

| Phím | Tác dụng |
|---|---|
| ← / → | Chương trước / sau |
| Space, PageUp/PageDown, ↑/↓ | Cuộn |
| Ctrl + / Ctrl − / Ctrl 0 | Tăng / giảm / mặc định cỡ chữ |
| Ctrl+O | Mở file |
| Ctrl+F | Tìm trong sách |
| T | Mục lục |
| Ctrl+B | Ẩn/hiện cột trái |
| F11 | Toàn màn hình |
| Esc | Đóng bảng cài đặt / panel |

Dữ liệu (tiến độ, cài đặt, bản phân tích sách) nằm ở `~/.local/share/dev.local.reader/`. File sách gốc không bị sửa.

## Phát triển

Cần Node 22.18 trở lên và Rust; trên Ubuntu cần thêm `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev`.

```bash
npm install
npm run tauri dev      # chạy app với hot reload
npm run tauri build    # build bản .deb
./check.sh             # mọi kiểm tra và test, GitHub chạy đúng lệnh này
```

`npm run dev` (cổng 1430) mở được trong trình duyệt thường với backend giả (`src/devmock.ts`); file mẫu đặt trong `dev-samples/`. Thêm `?demo` (và `&theme=dark`, `&notoc`, `&lang=en`) vào địa chỉ để mở dữ liệu mẫu cố định trong `docs/demo/`, dùng để chụp ảnh màn hình:

```bash
google-chrome --headless=new --window-size=1440,900 --virtual-time-budget=8000 \
  --screenshot=docs/screenshot-light.png "http://localhost:1430/?demo&theme=light"
```

Thử bộ đọc với một file: `cd src-tauri && cargo run --example dump -- sach.epub` (dùng được cho mọi định dạng trừ PDF).

### Phát hành

`python3 tools/set_version.py 0.3.0`, viết [nhật ký thay đổi](CHANGELOG.md), rồi đẩy tag `v0.3.0`. GitHub Actions (`.github/workflows/build.yml`) kiểm tra, build `.deb`, `-setup.exe` và `.dmg` universal, đủ cả ba mới tạo Release. Các bước đầy đủ ở [Phát hành](docs/RELEASING.md).

### Tài liệu

- [Yêu cầu](docs/REQUIREMENTS.md): app phải làm được gì, và những gì chưa làm được
- [Kiến trúc](docs/ARCHITECTURE.md): mã nào nằm ở đâu, cách thêm một định dạng
- [Kiểm thử](docs/TESTING.md), [Thiết kế](docs/DESIGN.md), [Chuẩn code](docs/CODE_STYLE.md), [Bài học](docs/LESSONS.md)

### Giới hạn

- PDF scan (không có lớp chữ) chưa đọc được.
- PDF bố cục nhiều cột có thể bị ghép sai thứ tự dòng.
- MOBI/AZW có DRM, AZW3 (KF8) và KFX chưa đọc được. Hình ảnh trong sách chưa hiển thị.
- RTF dùng phông tiếng Việt cũ (TCVN3/.VnTime, VNI) sẽ ra sai dấu.
- Bản Windows/macOS chưa ký số (xem phần Cài đặt). Trên macOS, tự cập nhật chỉ mở file `.dmg`, bạn tự kéo vào Applications.

## Giấy phép

[MIT](LICENSE)
