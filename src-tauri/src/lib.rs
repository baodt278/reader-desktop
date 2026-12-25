use crate::i18n::t as tr;
pub mod epub;
mod fb2;
mod i18n;
mod mobi;
pub mod model;
mod rtf;
mod scan;
mod textbook;
mod txt;
mod update;

use model::{Book, LibEntry};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{ipc::Response, AppHandle, Manager, State};

struct Store {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    fn library_path(&self) -> PathBuf {
        self.dir.join("library.json")
    }
    fn book_path(&self, id: &str) -> PathBuf {
        self.dir.join("books").join(format!("{id}.json"))
    }
    fn read_library(&self) -> Vec<LibEntry> {
        fs::read(self.library_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    fn write_library(&self, lib: &[LibEntry]) -> Result<(), String> {
        write_atomic(
            &self.library_path(),
            &serde_json::to_vec_pretty(lib).map_err(err)?,
        )
    }
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn write_atomic(path: &PathBuf, data: &[u8]) -> Result<(), String> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(err)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data).map_err(err)?;
    fs::rename(&tmp, path).map_err(err)
}

/// FNV-1a 64 bit, ổn định giữa các lần chạy.
fn book_id(path: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in path.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn store_book(store: &Store, mut book: Book) -> Result<Book, String> {
    book.id = book_id(&book.path);
    let _g = store.lock.lock().unwrap();
    write_atomic(
        &store.book_path(&book.id),
        &serde_json::to_vec(&book).map_err(err)?,
    )?;
    let mut lib = store.read_library();
    let t = now();
    match lib.iter_mut().find(|e| e.id == book.id) {
        Some(e) => {
            e.title = book.title.clone();
            e.author = book.author.clone();
            e.opened = t;
        }
        None => lib.push(LibEntry {
            id: book.id.clone(),
            title: book.title.clone(),
            author: book.author.clone(),
            format: book.format.clone(),
            path: book.path.clone(),
            alias: String::new(),
            added: t,
            opened: t,
            progress: serde_json::Value::Null,
        }),
    }
    store.write_library(&lib)?;
    Ok(book)
}

/// Đọc sách theo phần mở rộng (mọi định dạng trừ PDF, PDF do frontend xử lý).
pub fn parse_book(path: &str) -> Result<Book, String> {
    let low = path.to_lowercase();
    let ext = low.rsplit('.').next().unwrap_or("");
    match ext {
        "epub" => epub::parse(path),
        "fb2" | "fbz" => fb2::parse(path),
        "zip" if low.ends_with(".fb2.zip") => fb2::parse(path),
        "mobi" | "prc" | "azw" => mobi::parse(path),
        "txt" => txt::parse(path),
        "rtf" => rtf::parse(path),
        _ => Err(tr("Định dạng chưa hỗ trợ", "Unsupported format")),
    }
}

#[tauri::command]
async fn import_book(path: String, store: State<'_, Store>) -> Result<Book, String> {
    let p = path.clone();
    let book = tauri::async_runtime::spawn_blocking(move || {
        std::panic::catch_unwind(|| parse_book(&p))
            .unwrap_or_else(|_| Err(tr("File lỗi khi phân tích", "Failed to parse the file")))
    })
    .await
    .map_err(err)??;
    store_book(&store, book)
}

#[tauri::command]
fn save_book(book: Book, store: State<'_, Store>) -> Result<Book, String> {
    store_book(&store, book)
}

#[tauri::command]
fn find_book(path: String, store: State<'_, Store>) -> Option<String> {
    let id = book_id(&path);
    store.book_path(&id).exists().then_some(id)
}

#[tauri::command]
fn read_file(path: String) -> Result<Response, String> {
    fs::read(&path)
        .map(Response::new)
        .map_err(|e| format!("{} {path}: {e}", tr("Không đọc được", "Cannot read")))
}

#[tauri::command]
fn library(store: State<'_, Store>) -> Vec<LibEntry> {
    let mut lib = store.read_library();
    lib.sort_by(|a, b| b.opened.cmp(&a.opened));
    lib
}

#[tauri::command]
fn load_book(id: String, store: State<'_, Store>) -> Result<Book, String> {
    let data = fs::read(store.book_path(&id)).map_err(|_| {
        tr(
            "Sách không còn trong thư viện",
            "Book is no longer in the library",
        )
    })?;
    let book: Book = serde_json::from_slice(&data).map_err(err)?;
    let _g = store.lock.lock().unwrap();
    let mut lib = store.read_library();
    if let Some(e) = lib.iter_mut().find(|e| e.id == id) {
        e.opened = now();
        store.write_library(&lib)?;
    }
    Ok(book)
}

#[tauri::command]
fn update_entry(
    id: String,
    alias: Option<String>,
    progress: Option<serde_json::Value>,
    store: State<'_, Store>,
) -> Result<(), String> {
    let _g = store.lock.lock().unwrap();
    let mut lib = store.read_library();
    if let Some(e) = lib.iter_mut().find(|e| e.id == id) {
        if let Some(a) = alias {
            e.alias = a;
        }
        if let Some(p) = progress {
            e.progress = p;
        }
        store.write_library(&lib)?;
    }
    Ok(())
}

#[tauri::command]
fn remove_book(id: String, store: State<'_, Store>) -> Result<(), String> {
    let _g = store.lock.lock().unwrap();
    let mut lib = store.read_library();
    lib.retain(|e| e.id != id);
    store.write_library(&lib)?;
    let _ = fs::remove_file(store.book_path(&id));
    Ok(())
}

#[tauri::command]
fn get_settings(store: State<'_, Store>) -> serde_json::Value {
    fs::read(store.dir.join("settings.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value, store: State<'_, Store>) -> Result<(), String> {
    write_atomic(
        &store.dir.join("settings.json"),
        &serde_json::to_vec_pretty(&settings).map_err(err)?,
    )
}

/// Danh sách phông đã cài trên máy.
#[tauri::command]
async fn list_fonts() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut fams = system_font_families();
        fams.retain(|s| !s.is_empty() && !s.starts_with('.'));
        fams.sort_by_key(|s| s.to_lowercase());
        fams.dedup();
        fams
    })
    .await
    .unwrap_or_default()
}

/// Linux: hỏi fontconfig (tên họ phông đúng như WebKitGTK dùng).
#[cfg(target_os = "linux")]
fn system_font_families() -> Vec<String> {
    let out = std::process::Command::new("fc-list")
        .args([":", "family"])
        .output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split(',').next())
        .map(|s| s.trim().to_string())
        .collect()
}

/// macOS / Windows: đọc thư mục phông của hệ thống.
#[cfg(not(target_os = "linux"))]
fn system_font_families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    db.faces()
        .filter_map(|f| f.families.first().map(|(n, _)| n.trim().to_string()))
        .collect()
}

/// WebKitGTK lấy hinting theo GNOME (thường là "medium"), làm nét chữ cứng.
/// Đặt "slight" cho riêng app, giống cách Chromium/Electron hiển thị.
#[cfg(target_os = "linux")]
fn soften_fonts() {
    use gtk::prelude::*;
    if let Some(s) = gtk::Settings::default() {
        s.set_property("gtk-xft-antialias", 1i32);
        s.set_property("gtk-xft-hinting", 1i32);
        s.set_property("gtk-xft-hintstyle", "hintslight");
    }
}

/// Thư mục sách mặc định: Documents (theo hệ điều hành), không có thì thư mục nhà.
#[tauri::command]
fn default_dir(app: AppHandle) -> String {
    let p = app.path();
    p.document_dir()
        .ok()
        .filter(|d| d.is_dir())
        .or_else(|| p.home_dir().ok())
        .unwrap_or_else(|| PathBuf::from("/"))
        .to_string_lossy()
        .into_owned()
}

#[tauri::command]
async fn scan_dir(path: String) -> Result<scan::DirNode, String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err(format!(
            "{} {path}",
            tr("Không mở được thư mục", "Cannot open folder")
        ));
    }
    tauri::async_runtime::spawn_blocking(move || scan::scan(&p))
        .await
        .map_err(err)
}

fn app_version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Bản mới trên GitHub Releases (None nếu đang dùng bản mới nhất).
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Option<update::UpdateInfo>, String> {
    let v = app_version(&app);
    tauri::async_runtime::spawn_blocking(move || update::check(&v))
        .await
        .map_err(err)?
}

/// Tải bản mới, đối chiếu SHA-256 rồi cài (cách cài tuỳ hệ điều hành, xem update.rs).
#[tauri::command]
async fn apply_update(app: AppHandle) -> Result<update::Applied, String> {
    let v = app_version(&app);
    tauri::async_runtime::spawn_blocking(move || update::apply(&v))
        .await
        .map_err(err)?
}

#[tauri::command]
fn app_info(app: AppHandle) -> String {
    app_version(&app)
}

#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart();
}

#[tauri::command]
fn exit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn set_lang(lang: String) {
    i18n::set(&lang);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            soften_fonts();
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(dir.join("books"))?;
            app.manage(Store {
                dir,
                lock: Mutex::new(()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            import_book,
            save_book,
            find_book,
            read_file,
            library,
            load_book,
            update_entry,
            remove_book,
            get_settings,
            save_settings,
            default_dir,
            scan_dir,
            list_fonts,
            check_update,
            apply_update,
            app_info,
            restart_app,
            exit_app,
            set_lang
        ])
        .run(tauri::generate_context!())
        .expect("error while running app");
}
