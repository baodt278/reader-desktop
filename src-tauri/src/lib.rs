use lang::tr;
pub mod epub;
mod fb2;
mod lang;
mod mobi;
pub mod model;
mod rtf;
mod scan;
mod textbook;
mod txt;
mod update;

use model::{Book, LibEntry};
use std::fs;
use std::path::{Path, PathBuf};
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
    /// None when the id is not one we made, so that no id can lead out of the folder.
    fn book_path(&self, id: &str) -> Option<PathBuf> {
        is_book_id(id).then(|| self.dir.join("books").join(format!("{id}.json")))
    }
    fn read_library(&self) -> Vec<LibEntry> {
        read_json(&self.library_path()).unwrap_or_default()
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

/// None when there is no such file. A broken one is renamed and kept, never overwritten.
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let data = fs::read(path).ok()?;
    let value = serde_json::from_slice(&data).ok();
    if value.is_none() {
        let _ = fs::rename(path, path.with_extension("json.broken"));
    }
    value
}

/// What book_id makes: 16 small hexadecimal digits.
fn is_book_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// FNV-1a 64 bit: gives the same id every time the app runs.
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
        &store.book_path(&book.id).ok_or("bad book id")?,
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

/// Reads a book by the ending of its name (every format but PDF, which the page reads itself).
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
        _ => Err(tr("Unsupported format", "Định dạng chưa hỗ trợ").into()),
    }
}

#[tauri::command]
async fn import_book(path: String, store: State<'_, Store>) -> Result<Book, String> {
    let p = path.clone();
    let book = tauri::async_runtime::spawn_blocking(move || {
        std::panic::catch_unwind(|| parse_book(&p)).unwrap_or_else(|_| {
            Err(tr("Failed to parse the file", "File lỗi khi phân tích").into())
        })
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
    store.book_path(&id)?.exists().then_some(id)
}

/// The page only ever needs the bytes of a book, so nothing else on this computer can be read this way.
fn read_book_file(path: &str) -> Result<Vec<u8>, String> {
    if !scan::is_book(path) {
        return Err(tr("Unsupported format", "Định dạng chưa hỗ trợ").into());
    }
    fs::read(path).map_err(|e| trf!("Cannot read {path}: {e}", "Không đọc được {path}: {e}"))
}

#[tauri::command]
fn read_file(path: String) -> Result<Response, String> {
    read_book_file(&path).map(Response::new)
}

#[tauri::command]
fn library(store: State<'_, Store>) -> Vec<LibEntry> {
    let mut lib = store.read_library();
    lib.sort_by_key(|e| std::cmp::Reverse(e.opened));
    lib
}

#[tauri::command]
fn load_book(id: String, store: State<'_, Store>) -> Result<Book, String> {
    let data = store
        .book_path(&id)
        .and_then(|p| fs::read(p).ok())
        .ok_or_else(|| {
            tr(
                "Book is no longer in the library",
                "Sách không còn trong thư viện",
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
    if let Some(path) = store.book_path(&id) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}

#[tauri::command]
fn get_settings(store: State<'_, Store>) -> serde_json::Value {
    read_json(&store.dir.join("settings.json")).unwrap_or(serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value, store: State<'_, Store>) -> Result<(), String> {
    write_atomic(
        &store.dir.join("settings.json"),
        &serde_json::to_vec_pretty(&settings).map_err(err)?,
    )
}

/// The fonts installed on this computer.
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

/// Linux: ask fontconfig, whose family names are the ones WebKitGTK uses.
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

/// macOS / Windows: read the font folders of the system.
#[cfg(not(target_os = "linux"))]
fn system_font_families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    db.faces()
        .filter_map(|f| f.families.first().map(|(n, _)| n.trim().to_string()))
        .collect()
}

/// WebKitGTK takes its hinting from GNOME (usually "medium"), which makes the strokes hard.
/// Use "slight" for this app only, the way Chromium and Electron draw text.
#[cfg(target_os = "linux")]
fn soften_fonts() {
    use gtk::prelude::*;
    if let Some(s) = gtk::Settings::default() {
        s.set_property("gtk-xft-antialias", 1i32);
        s.set_property("gtk-xft-hinting", 1i32);
        s.set_property("gtk-xft-hintstyle", "hintslight");
    }
}

/// Where books are looked for at first: Documents of this system, or the home folder when there is none.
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
        return Err(trf!(
            "Cannot open folder {path}",
            "Không mở được thư mục {path}"
        ));
    }
    tauri::async_runtime::spawn_blocking(move || scan::scan(&p))
        .await
        .map_err(err)
}

fn app_version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

/// The newer version on GitHub Releases, None when this is the newest.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Option<update::UpdateInfo>, String> {
    let v = app_version(&app);
    tauri::async_runtime::spawn_blocking(move || update::check(&v))
        .await
        .map_err(err)?
}

/// Downloads the new version, checks its SHA-256 and installs it (how depends on the system, see update.rs).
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
    lang::set(&lang);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_books() {
        let dir = std::env::temp_dir().join(format!("reader-read-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = |name: &str| {
            let path = dir.join(name);
            fs::write(&path, name).unwrap();
            path.to_string_lossy().into_owned()
        };
        assert_eq!(read_book_file(&file("a.PDF")).unwrap(), b"a.PDF");
        assert_eq!(read_book_file(&file("a.fb2.zip")).unwrap(), b"a.fb2.zip");
        for name in ["id_ed25519", "a.zip", "a.pdf.key", "pdf", "settings.json"] {
            let path = file(name);
            assert_eq!(read_book_file(&path).unwrap_err(), "Unsupported format");
        }
        assert!(read_book_file(&file("b.pdf").replace("b.pdf", "gone.pdf")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    /// The ids are file names on people's computers: another id would lose their reading position.
    #[test]
    fn the_id_of_a_path_never_changes() {
        assert_eq!(book_id(""), "cbf29ce484222325");
        assert_eq!(book_id("a"), "af63dc4c8601ec8c");
    }

    #[test]
    fn a_book_is_only_looked_for_among_the_books() {
        assert!(is_book_id("af63dc4c8601ec8c"));
        for bad in [
            "",
            "../library",
            "..",
            "af63dc4c8601ec8",
            "AF63DC4C8601EC8C",
            "/etc/passwd00000",
        ] {
            assert!(!is_book_id(bad), "{bad}");
        }
    }

    /// It may be the only trace of where someone was in every book.
    #[test]
    fn a_broken_file_is_kept_aside() {
        let dir = std::env::temp_dir().join(format!("reader-broken-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("library.json");
        assert!(read_json::<Vec<LibEntry>>(&path).is_none());
        fs::write(&path, "[ half").unwrap();
        assert!(read_json::<Vec<LibEntry>>(&path).is_none());
        assert_eq!(
            fs::read_to_string(dir.join("library.json.broken")).unwrap(),
            "[ half"
        );
        fs::write(&path, "[]").unwrap();
        assert!(read_json::<Vec<LibEntry>>(&path).unwrap().is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
}
