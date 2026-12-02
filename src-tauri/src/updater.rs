use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub html_url: String,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

const REPO: &str = "TypoStudio/ssh-tunnel-manager";

pub async fn check(current_version: &str) -> Result<Option<UpdateInfo>, String> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let client = reqwest::Client::builder()
        .user_agent("SSHTunnel4Tauri")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let res = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.status().is_success() {
        return Ok(None);
    }

    let release: GitHubRelease = res.json().await.map_err(|e| e.to_string())?;
    let remote = release.tag_name.trim_start_matches('v').to_string();

    if !is_newer(&remote, current_version) {
        return Ok(None);
    }

    #[cfg(target_os = "macos")]
    let suffix = ".dmg";
    #[cfg(target_os = "windows")]
    let suffix = "setup.exe";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let suffix = ".AppImage";

    let download_url = release
        .assets
        .iter()
        .find(|a| a.name.ends_with(suffix))
        .map(|a| a.browser_download_url.clone());

    Ok(Some(UpdateInfo {
        version: remote,
        html_url: release.html_url,
        download_url,
    }))
}

/// Download the asset emitting progress events, then run the platform-specific
/// install flow (mount+copy for DMG, launch installer for setup.exe).
pub async fn install(app: AppHandle, download_url: String) -> Result<(), String> {
    let cache_dir = dirs::cache_dir()
        .unwrap_or_else(|| std::env::temp_dir())
        .join("SSHTunnel");
    std::fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;

    let file_name = download_url
        .rsplit('/')
        .next()
        .unwrap_or("update.bin")
        .to_string();
    let dest = cache_dir.join(&file_name);
    let _ = std::fs::remove_file(&dest);

    let client = reqwest::Client::builder()
        .user_agent("SSHTunnel4Tauri")
        .build()
        .map_err(|e| e.to_string())?;

    let res = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("download failed: HTTP {}", res.status()));
    }
    let total = res.content_length().unwrap_or(0);

    let mut file = tokio::fs::File::create(&dest).await.map_err(|e| e.to_string())?;
    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();
    let mut last_emit = std::time::Instant::now();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        tokio::io::AsyncWriteExt::write_all(&mut file, &chunk)
            .await
            .map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        if last_emit.elapsed() >= std::time::Duration::from_millis(80) {
            let _ = app.emit("update-download-progress", DownloadProgress { downloaded, total });
            last_emit = std::time::Instant::now();
        }
    }
    tokio::io::AsyncWriteExt::flush(&mut file)
        .await
        .map_err(|e| e.to_string())?;
    let _ = app.emit("update-download-progress", DownloadProgress { downloaded, total });
    drop(file);

    #[cfg(target_os = "macos")]
    {
        install_dmg(&dest, &app).await?;
    }
    #[cfg(target_os = "windows")]
    {
        install_setup_exe(&dest, &app)?;
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let _ = dest;
        return Err("auto-install not supported on this platform".into());
    }

    Ok(())
}

#[cfg(target_os = "macos")]
async fn install_dmg(dmg_path: &PathBuf, app: &AppHandle) -> Result<(), String> {
    use std::process::Command;

    // Mount
    let out = Command::new("/usr/bin/hdiutil")
        .args(["attach"])
        .arg(dmg_path)
        .args(["-nobrowse", "-noverify", "-noautoopen", "-plist"])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "hdiutil attach failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let plist = String::from_utf8_lossy(&out.stdout).into_owned();
    let mount_point = parse_mount_point(&plist).ok_or("no mount point found in DMG")?;

    // Locate .app
    let entries = std::fs::read_dir(&mount_point).map_err(|e| e.to_string())?;
    let app_name = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.ends_with(".app"))
        .ok_or("no .app in DMG")?;
    let source_app = PathBuf::from(&mount_point).join(&app_name);

    // Target: sibling of current bundle (…/Applications/<AppName>.app)
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    // current_exe = <bundle>/Contents/MacOS/<binary>. Bundle is 3 levels up.
    let bundle = current
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .ok_or("cannot locate current .app bundle")?
        .to_path_buf();
    let parent_dir = bundle
        .parent()
        .ok_or("cannot locate bundle parent")?
        .to_path_buf();
    let dest_app = parent_dir.join(&app_name);

    // Remove old, copy new
    let rm_status = Command::new("/bin/rm")
        .args(["-rf"])
        .arg(&bundle)
        .status()
        .map_err(|e| e.to_string())?;
    if !rm_status.success() {
        let _ = detach(&mount_point);
        return Err("failed to remove old app".into());
    }
    let cp_status = Command::new("/bin/cp")
        .args(["-R"])
        .arg(&source_app)
        .arg(&dest_app)
        .status()
        .map_err(|e| e.to_string())?;
    let _ = detach(&mount_point);
    let _ = std::fs::remove_file(dmg_path);
    if !cp_status.success() {
        return Err("failed to copy new app".into());
    }
    let _ = Command::new("/usr/bin/xattr")
        .args(["-rd", "com.apple.quarantine"])
        .arg(&dest_app)
        .status();

    let _ = Command::new("/usr/bin/open").arg(&dest_app).spawn();

    // Defer exit slightly so the open call latches.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        handle.exit(0);
    });
    Ok(())
}

#[cfg(target_os = "macos")]
fn detach(mount_point: &str) -> std::io::Result<()> {
    use std::process::Command;
    Command::new("/usr/bin/hdiutil")
        .args(["detach"])
        .arg(mount_point)
        .arg("-quiet")
        .status()
        .map(|_| ())
}

#[cfg(target_os = "macos")]
fn parse_mount_point(plist: &str) -> Option<String> {
    // hdiutil -plist output: look for the first <key>mount-point</key> value.
    let mut iter = plist.split("<key>mount-point</key>");
    iter.next()?;
    let after = iter.next()?;
    let start = after.find("<string>")? + "<string>".len();
    let end = after[start..].find("</string>")?;
    Some(after[start..start + end].trim().to_string())
}

#[cfg(target_os = "windows")]
fn install_setup_exe(exe_path: &PathBuf, app: &AppHandle) -> Result<(), String> {
    use std::process::Command;
    Command::new(exe_path)
        .args(["/SILENT", "/SUPPRESSMSGBOXES"])
        .spawn()
        .map_err(|e| e.to_string())?;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        handle.exit(0);
    });
    Ok(())
}

fn is_newer(remote: &str, current: &str) -> bool {
    let r: Vec<u32> = remote.split('.').filter_map(|s| s.parse().ok()).collect();
    let c: Vec<u32> = current.split('.').filter_map(|s| s.parse().ok()).collect();
    for i in 0..r.len().max(c.len()) {
        let rv = r.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        if rv > cv {
            return true;
        }
        if rv < cv {
            return false;
        }
    }
    false
}
