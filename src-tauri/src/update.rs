//! Tự cập nhật từ GitHub Releases: kiểm tra bản mới, tải gói cài (đối chiếu SHA-256 do GitHub
//! công bố) rồi cài:
//! - Linux: `.deb` qua `pkexec apt-get install` (hệ thống hỏi mật khẩu), xong mở lại app.
//! - Windows: chạy bộ cài `-setup.exe` rồi thoát app để bộ cài thay file.
//! - macOS: mở file `.dmg`, người dùng kéo Reader vào Applications.

use crate::i18n::t;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/baodt278/reader-desktop/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/baodt278/reader-desktop/releases/download/";
const MAX_SIZE: u64 = 200 * 1024 * 1024;

/// Kết quả cài: `installed` (đã cài, mở lại app), `launched` (đã mở bộ cài, app cần thoát),
/// `opened` (đã mở .dmg, người dùng tự kéo vào Applications).
#[derive(Serialize)]
pub struct Applied {
    pub version: String,
    pub mode: &'static str,
}

#[derive(Serialize, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub current: String,
    pub notes: String,
    pub page: String,
    pub size: u64,
}

struct Asset {
    info: UpdateInfo,
    url: String,
    sha256: String,
}

fn agent(timeout: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(timeout))
        .user_agent("reader-desktop-updater")
        .build()
}

/// "v0.1.10" → [0, 1, 10]
fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches('v')
        .split(|c: char| c == '.' || c == '-' || c == '+')
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parse_version(latest) > parse_version(current)
}

fn fetch_latest(current: &str) -> Result<Option<Asset>, String> {
    let body = agent(20)
        .get(LATEST)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| {
            format!(
                "{}: {e}",
                t("Không kiểm tra được bản mới", "Could not check for updates")
            )
        })?
        .into_string()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().unwrap_or_default();
    if tag.is_empty()
        || v["draft"].as_bool() == Some(true)
        || v["prerelease"].as_bool() == Some(true)
    {
        return Ok(None);
    }
    if !is_newer(tag, current) {
        return Ok(None);
    }
    let suffix = asset_suffix();
    // bản phát hành mới mà CI chưa đính kèm xong gói cài thì coi như chưa có
    let Some(asset) = v["assets"].as_array().into_iter().flatten().find(|a| {
        let n = a["name"].as_str().unwrap_or_default();
        n.ends_with(&suffix)
    }) else {
        return Ok(None);
    };
    let url = asset["browser_download_url"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let sha256 = asset["digest"]
        .as_str()
        .unwrap_or_default()
        .trim_start_matches("sha256:")
        .to_lowercase();
    if !url.starts_with(DOWNLOAD_PREFIX) || sha256.len() != 64 {
        return Ok(None);
    }
    Ok(Some(Asset {
        info: UpdateInfo {
            version: tag.trim_start_matches('v').to_string(),
            current: current.to_string(),
            notes: v["body"].as_str().unwrap_or_default().to_string(),
            page: v["html_url"].as_str().unwrap_or_default().to_string(),
            size: asset["size"].as_u64().unwrap_or(0),
        },
        url,
        sha256,
    }))
}

/// Đuôi tên gói cài của nền tảng này, khớp tên file Tauri tạo ra trong CI.
fn asset_suffix() -> String {
    if cfg!(target_os = "windows") {
        "_x64-setup.exe".into()
    } else if cfg!(target_os = "macos") {
        "_universal.dmg".into()
    } else {
        let arch = match std::env::consts::ARCH {
            "x86_64" => "amd64",
            "aarch64" => "arm64",
            a => a,
        };
        format!("_{arch}.deb")
    }
}

pub fn check(current: &str) -> Result<Option<UpdateInfo>, String> {
    Ok(fetch_latest(current)?.map(|a| a.info))
}

fn download(a: &Asset) -> Result<PathBuf, String> {
    let dl_err = |e: &dyn std::fmt::Display| {
        format!("{}: {e}", t("Tải bản cập nhật lỗi", "Download failed"))
    };
    let resp = agent(300).get(&a.url).call().map_err(|e| dl_err(&e))?;
    let mut buf = Vec::with_capacity(a.info.size as usize);
    resp.into_reader()
        .take(MAX_SIZE)
        .read_to_end(&mut buf)
        .map_err(|e| dl_err(&e))?;
    let hash = Sha256::digest(&buf);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    if hex != a.sha256 {
        return Err(t(
            "File tải về không khớp mã SHA-256 của GitHub, đã huỷ cập nhật",
            "Downloaded file does not match GitHub's SHA-256, update cancelled",
        ));
    }
    // thư mục tạm riêng; apt (user _apt) cần đọc được file nên để quyền 0644
    let dir = std::env::temp_dir().join(format!("reader-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ext = a.url.rsplit('.').next().unwrap_or("bin");
    let path = dir.join(format!("Reader_{}.{ext}", a.info.version));
    std::fs::write(&path, &buf).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644));
    }
    Ok(path)
}

/// Tải và cài bản mới nhất.
pub fn apply(current: &str) -> Result<Applied, String> {
    let a =
        fetch_latest(current)?.ok_or_else(|| t("Đang dùng bản mới nhất", "Already up to date"))?;
    let path = download(&a)?;
    let version = a.info.version.clone();
    install(&path).map(|mode| Applied { version, mode })
}

#[cfg(target_os = "linux")]
fn install(path: &std::path::Path) -> Result<&'static str, String> {
    let out = std::process::Command::new("pkexec")
        .args(["apt-get", "install", "-y"])
        .arg(path)
        .output()
        .map_err(|e| {
            format!(
                "{}: {e}",
                t("Không chạy được pkexec", "Could not run pkexec")
            )
        })?;
    let _ = std::fs::remove_dir_all(path.parent().unwrap_or(path));
    match out.status.code() {
        Some(0) => Ok("installed"),
        // 126: bấm Huỷ ở hộp thoại mật khẩu, 127: không xác thực được
        Some(126) | Some(127) => Err(t("Đã huỷ cập nhật", "Update cancelled")),
        _ => {
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err
                .lines()
                .filter(|l| !l.trim().is_empty())
                .last()
                .unwrap_or("?");
            Err(format!(
                "{}: {last}",
                t("Cài bản cập nhật lỗi", "Install failed")
            ))
        }
    }
}

/// Windows: mở bộ cài NSIS; app thoát ngay sau đó (frontend gọi exit_app) để bộ cài thay file.
#[cfg(target_os = "windows")]
fn install(path: &std::path::Path) -> Result<&'static str, String> {
    std::process::Command::new(path).spawn().map_err(|e| {
        format!(
            "{}: {e}",
            t("Không mở được bộ cài", "Could not start the installer")
        )
    })?;
    Ok("launched")
}

/// macOS: mở .dmg trong Finder; ứng dụng chưa ký nên không tự thay thế được trong /Applications.
#[cfg(target_os = "macos")]
fn install(path: &std::path::Path) -> Result<&'static str, String> {
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .map_err(|e| {
            format!(
                "{}: {e}",
                t("Không mở được file .dmg", "Could not open the .dmg")
            )
        })?;
    Ok("opened")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(is_newer("v0.2.0", "0.1.12"));
        assert!(!is_newer("v0.1.5", "0.1.5"));
        assert!(!is_newer("v0.1.4", "0.1.5"));
    }

    /// Cần mạng: `cargo test --lib update -- --ignored`. Chỉ tải và kiểm tra SHA-256, không cài.
    #[test]
    #[ignore]
    fn downloads_latest_from_github() {
        let a = fetch_latest("0.0.1").unwrap().expect("có bản mới");
        let path = download(&a).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() > 1_000_000);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert!(check("999.0.0").unwrap().is_none());
    }
}
