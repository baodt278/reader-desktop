//! Updates from GitHub Releases: look for a new version, download the package (compared with the
//! SHA-256 GitHub publishes), then install it:
//! - - Linux: the `.deb` through `pkexec apt-get install` (the system asks for the password), then reopen the app.
//! - - Windows: run the `-setup.exe` and quit, so that the installer can replace the files.
//! - - macOS: open the `.dmg`, people drag Reader into Applications.

use crate::{lang::tr, trf};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/baodt278/reader-desktop/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/baodt278/reader-desktop/releases/download/";
const MAX_SIZE: u64 = 200 * 1024 * 1024;

/// How it ended: `installed` (done, reopen the app), `launched` (the installer runs, the app must quit),
/// `opened` (the .dmg is open, people drag it into Applications).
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
        .split(['.', '-', '+'])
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
            trf!(
                "Could not check for updates: {e}",
                "Không kiểm tra được bản mới: {e}"
            )
        })?
        .into_string()
        .map_err(|e| e.to_string())?;
    let release = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(pick(&release, current))
}

/// The package for this system in GitHub's answer, None when there is nothing newer.
fn pick(v: &serde_json::Value, current: &str) -> Option<Asset> {
    let tag = v["tag_name"].as_str().unwrap_or_default();
    if tag.is_empty()
        || v["draft"].as_bool() == Some(true)
        || v["prerelease"].as_bool() == Some(true)
    {
        return None;
    }
    if !is_newer(tag, current) {
        return None;
    }
    let suffix = asset_suffix();
    // a release can exist before CI has attached its packages. Then there is no update yet
    let asset = v["assets"].as_array().into_iter().flatten().find(|a| {
        let n = a["name"].as_str().unwrap_or_default();
        n.ends_with(&suffix)
    })?;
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
        return None;
    }
    Some(Asset {
        info: UpdateInfo {
            version: tag.trim_start_matches('v').to_string(),
            current: current.to_string(),
            notes: v["body"].as_str().unwrap_or_default().to_string(),
            page: v["html_url"].as_str().unwrap_or_default().to_string(),
            size: asset["size"].as_u64().unwrap_or(0),
        },
        url,
        sha256,
    })
}

/// How the package for this system ends, as Tauri names the files in CI.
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
    let dl_err =
        |e: &dyn std::fmt::Display| trf!("Download failed: {e}", "Tải bản cập nhật lỗi: {e}");
    let resp = agent(300).get(&a.url).call().map_err(|e| dl_err(&e))?;
    let mut buf = Vec::with_capacity(a.info.size as usize);
    resp.into_reader()
        .take(MAX_SIZE)
        .read_to_end(&mut buf)
        .map_err(|e| dl_err(&e))?;
    let hash = Sha256::digest(&buf);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    if hex != a.sha256 {
        return Err(tr(
            "Downloaded file does not match GitHub's SHA-256, update cancelled",
            "File tải về không khớp mã SHA-256 của GitHub, đã huỷ cập nhật",
        )
        .into());
    }
    // a temporary folder of its own; apt (user _apt) must be able to read the file, hence 0644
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

/// Downloads and installs the newest version.
pub fn apply(current: &str) -> Result<Applied, String> {
    let a =
        fetch_latest(current)?.ok_or_else(|| tr("Already up to date", "Đang dùng bản mới nhất"))?;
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
        .map_err(|e| trf!("Could not run pkexec: {e}", "Không chạy được pkexec: {e}"))?;
    let _ = std::fs::remove_dir_all(path.parent().unwrap_or(path));
    match out.status.code() {
        Some(0) => Ok("installed"),
        // 126: the password dialog was cancelled, 127: not authenticated
        Some(126) | Some(127) => Err(tr("Update cancelled", "Đã huỷ cập nhật").into()),
        _ => {
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("?");
            Err(trf!(
                "Install failed: {last}",
                "Cài bản cập nhật lỗi: {last}"
            ))
        }
    }
}

/// Windows: open the NSIS installer; the app quits right after (the page calls exit_app) so that it can replace the files.
#[cfg(target_os = "windows")]
fn install(path: &std::path::Path) -> Result<&'static str, String> {
    std::process::Command::new(path).spawn().map_err(|e| {
        trf!(
            "Could not start the installer: {e}",
            "Không mở được bộ cài: {e}"
        )
    })?;
    Ok("launched")
}

/// macOS: open the .dmg in Finder; an unsigned app cannot replace itself in /Applications.
#[cfg(target_os = "macos")]
fn install(path: &std::path::Path) -> Result<&'static str, String> {
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .map_err(|e| {
            trf!(
                "Could not open the .dmg: {e}",
                "Không mở được file .dmg: {e}"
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

    #[test]
    fn takes_only_newer_packages_of_this_repository() {
        let release = |tag: &str, url: &str, digest: &str| {
            serde_json::json!({ "tag_name": tag, "body": "b", "assets": [
                { "name": "Reader.sig", "browser_download_url": url, "digest": digest },
                { "name": format!("Reader_9{}", asset_suffix()), "size": 5, "browser_download_url": url, "digest": digest },
            ] })
        };
        let url = format!("{DOWNLOAD_PREFIX}v0.3.0/a.deb");
        let hash = format!("sha256:{}", "A".repeat(64));
        let found = pick(&release("v0.3.0", &url, &hash), "0.2.0").unwrap();
        assert_eq!(found.info.version, "0.3.0");
        assert_eq!(found.info.size, 5);
        assert_eq!(found.sha256, "a".repeat(64));
        assert!(pick(&release("v0.2.0", &url, &hash), "0.2.0").is_none());
        assert!(pick(
            &release("v0.3.0", "https://evil.example/a.deb", &hash),
            "0.2.0"
        )
        .is_none());
        assert!(pick(&release("v0.3.0", &url, ""), "0.2.0").is_none());
        let mut early = release("v0.3.0", &url, &hash);
        early["prerelease"] = true.into();
        assert!(pick(&early, "0.2.0").is_none());
        let not_uploaded = serde_json::json!({ "tag_name": "v0.3.0", "assets": [] });
        assert!(pick(&not_uploaded, "0.2.0").is_none());
    }

    /// Needs the network: `cargo test --lib update -- --ignored`. Only downloads and checks the SHA-256, installs nothing.
    #[test]
    #[ignore]
    fn downloads_latest_from_github() {
        let a = fetch_latest("0.0.1").unwrap().expect("a newer version");
        let path = download(&a).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() > 1_000_000);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert!(check("999.0.0").unwrap().is_none());
    }
}
