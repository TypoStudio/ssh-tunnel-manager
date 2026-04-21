use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub html_url: String,
    pub download_url: Option<String>,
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

const REPO: &str = "TypoStudio/ssh-tunnel-for-macos";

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
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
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

fn is_newer(remote: &str, current: &str) -> bool {
    let r: Vec<u32> = remote.split('.').filter_map(|s| s.parse().ok()).collect();
    let c: Vec<u32> = current.split('.').filter_map(|s| s.parse().ok()).collect();
    for i in 0..r.len().max(c.len()) {
        let rv = r.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        if rv > cv { return true; }
        if rv < cv { return false; }
    }
    false
}
