//! Looks for books in a folder (EPUB, PDF, FB2, MOBI, TXT, RTF) and keeps only the branches that have some.

use serde::Serialize;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

#[derive(Serialize)]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub mtime: u64,
}

#[derive(Serialize)]
pub struct DirNode {
    pub name: String,
    pub path: String,
    pub dirs: Vec<DirNode>,
    pub files: Vec<FileNode>,
}

const MAX_DEPTH: usize = 6;
const MAX_ENTRIES: usize = 20_000;

/// Goes by the ending of the name. The page has the same list in src/text.ts.
pub fn is_book(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        ".epub", ".pdf", ".fb2", ".fb2.zip", ".fbz", ".mobi", ".prc", ".azw", ".txt", ".rtf",
    ]
    .iter()
    .any(|e| n.ends_with(e))
}

fn natural_key(s: &str) -> String {
    s.to_lowercase()
}

pub fn scan(root: &Path) -> DirNode {
    let mut budget = MAX_ENTRIES;
    walk(root, 0, &mut budget).unwrap_or_else(|| DirNode {
        name: name_of(root),
        path: root.to_string_lossy().into_owned(),
        dirs: Vec::new(),
        files: Vec::new(),
    })
}

fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

fn walk(dir: &Path, depth: usize, budget: &mut usize) -> Option<DirNode> {
    let rd = fs::read_dir(dir).ok()?;
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for entry in rd.flatten() {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "node_modules" {
            continue;
        }
        let Ok(ft) = entry.file_type() else { continue };
        let path = entry.path();
        if ft.is_dir() {
            if depth + 1 < MAX_DEPTH {
                if let Some(d) = walk(&path, depth + 1, budget) {
                    dirs.push(d);
                }
            }
        } else if (ft.is_file() || ft.is_symlink()) && is_book(&name) {
            let meta = fs::metadata(&path).ok();
            files.push(FileNode {
                name,
                path: path.to_string_lossy().into_owned(),
                size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                mtime: meta
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
            });
        }
    }
    if depth > 0 && dirs.is_empty() && files.is_empty() {
        return None;
    }
    dirs.sort_by_key(|d| natural_key(&d.name));
    files.sort_by_key(|f| natural_key(&f.name));
    Some(DirNode {
        name: name_of(dir),
        path: dir.to_string_lossy().into_owned(),
        dirs,
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_books_and_the_folders_that_have_some() {
        let dir = std::env::temp_dir().join(format!("reader-scan-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for f in [
            "b.txt",
            "A.EPUB",
            "photo.jpg",
            "deep/x/c.fb2.zip",
            "empty/n.md",
            ".git/d.pdf",
        ] {
            let path = dir.join(f);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let tree = scan(&dir);
        let files: Vec<&str> = tree.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(files, ["A.EPUB", "b.txt"]);
        let dirs: Vec<&str> = tree.dirs.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(dirs, ["deep"]);
        assert_eq!(tree.dirs[0].dirs[0].files[0].name, "c.fb2.zip");
        fs::remove_dir_all(dir).unwrap();
    }
}
