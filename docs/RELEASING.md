# Phát hành

Chỉ phát hành khi chủ dự án nói.

1. `python3 tools/set_version.py X.Y.Z`. Viết bản mới ở đầu [CHANGELOG.md](../CHANGELOG.md); chưa phát hành thì ghi "(chưa phát hành)" sau số phiên bản, tới lúc phát hành thì bỏ.
2. `./check.sh` và `./check.sh --audit` chạy qua hết.
3. Đi hết bảng "Thử tận tay" trong [TESTING.md](TESTING.md).
4. Gộp nhiều thay đổi nhỏ vào một bản. Bản thứ hai trong cùng một ngày chỉ để sửa lỗi nặng, vì mỗi bản là một lần làm phiền người dùng.
5. Gộp vào `main`, đẩy lên, chờ GitHub báo xanh.
6. Đẩy tag `vX.Y.Z`. GitHub kiểm lại, đóng gói `.deb` (Ubuntu 22.04), `-setup.exe` (Windows) và `.dmg` cho cả Intel lẫn Apple Silicon (macOS), rồi mới tạo bản phát hành, nên không có lúc nào bản phát hành thiếu gói. Mã SHA-256 của từng gói nằm trong phần tóm tắt của lần chạy.
7. Tải gói công khai về, cài thử.

Muốn có gói để thử mà không phát hành: trên GitHub mở Actions → build → Run workflow, gói nằm trong phần Artifacts của lần chạy đó 7 ngày.

## Không được đổi

- Đuôi tên gói: `_amd64.deb`, `_arm64.deb`, `_x64-setup.exe`, `_universal.dmg`. Ứng dụng đang cài trên máy người dùng tìm gói theo đuôi này; đổi là họ không bao giờ thấy bản mới.
- `identifier` trong `src-tauri/tauri.conf.json`. Nó là tên thư mục dữ liệu.
- Kho phải công khai, vì ứng dụng tải bản mới mà không đăng nhập.
