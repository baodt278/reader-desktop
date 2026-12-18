//! Ngôn ngữ cho thông báo lỗi và tên mặc định do backend tạo ra (frontend gọi `set_lang` khi khởi động).

use std::sync::atomic::{AtomicBool, Ordering};

static EN: AtomicBool = AtomicBool::new(false);

pub fn set(lang: &str) {
    EN.store(!lang.starts_with("vi"), Ordering::Relaxed);
}

pub fn en() -> bool {
    EN.load(Ordering::Relaxed)
}

/// Chọn câu theo ngôn ngữ hiện tại.
pub fn t(vi: &str, en_text: &str) -> String {
    if en() { en_text } else { vi }.to_string()
}
