# Reader

Muốn đọc truyện trong giờ làm, nhưng nhìn vào thì trông như đang làm việc với Claude.

Reader là trình đọc sách cho Ubuntu (EPUB, PDF, FB2, MOBI, TXT, RTF), giao diện mô phỏng Claude desktop: cột trái là "phiên làm việc", giữa là nội dung, dưới cùng là ô nhập như khung chat. Viết bằng Tauri 2 (Rust + WebKitGTK có sẵn của hệ thống) và TypeScript thuần, file cài chỉ khoảng 4 MB.

![Reader, nền sáng, có mục lục](docs/screenshot-light.png)

![Reader, nền tối](docs/screenshot-dark.png)

## Cài đặt

Tải file `Reader_<phiên bản>_amd64.deb` ở trang [Releases](https://github.com/baodt278/reader-desktop/releases) rồi cài (Ubuntu 22.04 trở lên, Debian 12, amd64):

```bash
sudo apt install ./Reader_0.1.6_amd64.deb
```

Mở "Reader" trong menu ứng dụng hoặc chạy `reader`.

## Tính năng

- **Thư mục sách:** mặc định là `~/Documents`. Cột trái hiện cây thư mục, chỉ gồm các file sách (`.epub`, `.pdf`, `.fb2`, `.fb2.zip`, `.fbz`, `.mobi`, `.prc`, `.azw`, `.txt`, `.rtf`). Đổi thư mục bằng "Mở thư mục", quét lại bằng nút ↻.
- **Đang đọc:** danh sách sách mở gần đây kèm % đã đọc. Khi mở app, cuốn đọc gần nhất tự mở lại đúng đoạn đang đọc.
- **Đọc theo chương**, có mục lục ở panel phải (phím `T`). Bảng Aa → "Chuyển chương" chọn **Từng chương** (mặc định, có nút chương trước/sau ở cuối chương) hoặc **Cuộn liền** (cuộn hết chương là sang luôn chương sau, kéo lên là về chương trước). Phím ←/→ nhảy chương ở cả hai chế độ. Với TXT/RTF không có mục lục, app tự nhận các dòng kiểu "Chương 12", "Quyển II", "Lời mở đầu"; nếu không có thì chia thành phần ~15.000 ký tự.
- **TXT:** tự đoán bảng mã (UTF-8, UTF-16, Windows-1258…) và tự ghép các dòng bị ngắt cứng thành đoạn.
- **Tìm trong sách**, không phân biệt dấu (Ctrl+F).
- **Tự cập nhật:** mỗi ngày app hỏi GitHub Releases một lần (tắt được ở bảng Aa → "Cập nhật", hoặc bấm "Kiểm tra ngay"). Có bản mới thì cột trái hiện thẻ "Có bản mới", bấm **Cập nhật**: app tải gói `.deb`, đối chiếu mã SHA-256 GitHub công bố, rồi cài bằng `pkexec apt-get install` (Ubuntu hỏi mật khẩu). Không bao giờ tự cài khi chưa bấm.
- **Cài đặt chữ** (nút Aa): kiểu chuyển chương, cỡ chữ, giãn dòng, độ rộng cột, phông có chân/không chân, căn lề, nền Tự động/Sáng/Giấy/Tối. Khi đổi cài đặt, app giữ nguyên đoạn đang đọc.

## Phím tắt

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

```bash
npm install
npm run tauri dev      # chạy app với hot reload
npm run tauri build    # build bản .deb
```

`npm run dev` (cổng 1430) mở được trong trình duyệt thường với backend giả (`src/devmock.ts`); file mẫu đặt trong `dev-samples/`. Thêm `?demo` (và `&theme=dark`, `&notoc`) vào địa chỉ để mở dữ liệu mẫu cố định trong `docs/demo/`, dùng để chụp ảnh màn hình:

```bash
google-chrome --headless=new --window-size=1440,900 --virtual-time-budget=8000 \
  --screenshot=docs/screenshot-light.png "http://localhost:1430/?demo&theme=light"
```

### Phát hành

Tăng số phiên bản ở `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` (phải giống nhau, nếu không apt sẽ bỏ qua bản mới), commit, rồi đẩy tag:

```bash
git tag v0.1.7 && git push origin v0.1.7
```

GitHub Actions (`.github/workflows/release.yml`) sẽ kiểm tra số phiên bản khớp tag, chạy test, build `.deb` trên Ubuntu 22.04 và đính kèm vào Release cùng tên (tự tạo nếu chưa có).

Kiểm tra bộ đọc: `cd src-tauri && cargo test && cargo run --example dump -- sach.epub` (dùng được cho mọi định dạng trừ PDF).

### Cấu trúc

- `src-tauri/src/epub.rs`: đọc EPUB 2/3 (container → OPF → spine, mục lục nav/NCX, tách chương theo anchor).
- `src-tauri/src/fb2.rs`: FictionBook 2, mỗi `<section>` có tiêu đề là một chương; phần chú thích thành chương riêng.
- `src-tauri/src/mobi.rs`: MOBI/PRC (giải nén PalmDOC và HUFF/CDIC), mục lục lấy từ liên kết `filepos`.
- `src-tauri/src/txt.rs`, `src-tauri/src/rtf.rs`: văn bản thuần và RTF (đậm/nghiêng, outline level của Word).
- `src-tauri/src/textbook.rs`: nhận diện tiêu đề chương, chia chương, đoán bảng mã.
- `src-tauri/src/update.rs`: kiểm tra, tải (kiểm SHA-256) và cài bản mới từ GitHub Releases.
- `src-tauri/src/scan.rs`: quét thư mục tìm file sách.
- `src-tauri/src/lib.rs`: lệnh Tauri, lưu thư viện/tiến độ/cài đặt dạng JSON.
- `src/pdf.ts`: pdf.js → dòng → đoạn văn; bỏ header/footer và số trang; chia chương theo outline (luôn ngắt đoạn ở trang đầu chương, các trang trước chương 1 thành "Mở đầu"), theo tiêu đề, hoặc theo nhóm 10 trang.
- `src/main.ts`: giao diện.

### Giới hạn

- PDF scan (không có lớp chữ) chưa đọc được.
- PDF bố cục nhiều cột có thể bị ghép sai thứ tự dòng.
- MOBI/AZW có DRM, AZW3 (KF8) và KFX chưa đọc được. Hình ảnh trong sách chưa hiển thị.
- RTF dùng phông tiếng Việt cũ (TCVN3/.VnTime, VNI) sẽ ra sai dấu.
- Hình ảnh trong sách bị bỏ qua.

## Giấy phép

[MIT](LICENSE)
