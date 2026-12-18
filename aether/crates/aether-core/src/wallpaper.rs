use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::AetherConfig;
use crate::home_dir;

const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif"];
const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "webm", "mov"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_video: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallhavenItem {
    pub id: String,
    pub path: String,
    pub resolution: String,
    pub thumb_small: String,
}

pub fn is_video_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| VIDEO_EXTS.contains(&s.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| IMAGE_EXTS.contains(&s.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Inspects live wallpaper daemons (`awww`, `swww`, `hyprpaper`) first so adaptive
/// theming always tracks the actual image currently displayed on screen.
pub fn query_live_wallpaper(cfg: &AetherConfig) -> Option<PathBuf> {
    for bin in ["awww", "swww"] {
        if let Ok(out) = Command::new(bin).arg("query").output()
            && out.status.success()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if let Some((_, rhs)) = line.split_once("image:") {
                    let candidate = PathBuf::from(rhs.trim());
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }

    if let Ok(out) = Command::new("hyprctl")
        .args(["hyprpaper", "listactive"])
        .output()
        && out.status.success()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some((_, rhs)) = line.split_once('=') {
                let candidate = PathBuf::from(rhs.trim());
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    if !cfg.wallpaper.current.is_empty() {
        let p = PathBuf::from(&cfg.wallpaper.current);
        if p.is_file() {
            return Some(p);
        }
    }

    list_local_wallpapers(Path::new(&cfg.wallpaper.directory))
        .into_iter()
        .find(|w| !w.is_video)
        .map(|w| w.path)
}

pub fn list_local_wallpapers(dir: &Path) -> Vec<WallpaperEntry> {
    let mut items = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return items;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_video = is_video_path(&path);
        if !is_video && !is_image_path(&path) {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("wallpaper")
            .to_string();
        items.push(WallpaperEntry {
            path,
            name,
            is_video,
        });
    }
    items.sort_by_key(|a| a.name.to_lowercase());
    items
}

pub fn apply_wallpaper(cfg: &AetherConfig, path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("wallpaper not found: {}", path.display()));
    }

    if is_video_path(path) {
        stop_video_wallpaper();
        let monitor = &cfg.display_zoom.monitor_name;
        let _ = Command::new("mpvpaper")
            .args([
                "-f",
                "-o",
                "no-audio loop hwdec=auto",
                monitor,
                &path.to_string_lossy(),
            ])
            .spawn();
        return Ok(());
    }

    stop_video_wallpaper();
    let bin = if command_exists("awww") {
        "awww"
    } else if command_exists("swww") {
        "swww"
    } else {
        return Err("neither awww nor swww is installed".to_string());
    };

    let status = Command::new(bin)
        .args([
            "img",
            &path.to_string_lossy(),
            "--transition-type",
            &cfg.wallpaper.transition,
            "--transition-fps",
            &cfg.wallpaper.transition_fps.to_string(),
            "--transition-duration",
            &format!("{:.2}", cfg.wallpaper.transition_duration),
        ])
        .status()
        .map_err(|e| format!("failed to launch {bin}: {e}"))?;

    if !status.success() {
        return Err(format!("{bin} img exited with {status}"));
    }
    Ok(())
}

pub fn stop_video_wallpaper() {
    let _ = Command::new("pkill").args(["-x", "mpvpaper"]).status();
}

pub fn set_video_wallpaper_paused(paused: bool) {
    let sig = if paused { "-STOP" } else { "-CONT" };
    let _ = Command::new("pkill").args([sig, "-x", "mpvpaper"]).status();
}

pub fn search_wallhaven(query: &str, page: u32) -> Result<Vec<WallhavenItem>, String> {
    let encoded: String = query
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_string()
            } else if c == ' ' {
                "+".to_string()
            } else {
                format!("%{:02X}", c as u8)
            }
        })
        .collect();

    let url = if encoded.is_empty() {
        format!(
            "https://wallhaven.cc/api/v1/search?sorting=toplist&purity=100&atleast=1920x1080&page={page}"
        )
    } else {
        format!(
            "https://wallhaven.cc/api/v1/search?q={encoded}&purity=100&atleast=1920x1080&page={page}"
        )
    };

    let resp: serde_json::Value = ureq::get(&url)
        .set("User-Agent", "AetherShell/2.0")
        .call()
        .map_err(|e| format!("wallhaven request failed: {e}"))?
        .into_json()
        .map_err(|e| format!("wallhaven parse failed: {e}"))?;

    let mut out = Vec::new();
    if let Some(arr) = resp.get("data").and_then(|v| v.as_array()) {
        for item in arr {
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let path = item
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let resolution = item
                .get("resolution")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let thumb_small = item
                .pointer("/thumbs/small")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            if !id.is_empty() && !path.is_empty() {
                out.push(WallhavenItem {
                    id,
                    path,
                    resolution,
                    thumb_small,
                });
            }
        }
    }
    Ok(out)
}

pub fn download_wallhaven(item: &WallhavenItem, target_dir: &Path) -> Result<PathBuf, String> {
    let dir = if target_dir.as_os_str().is_empty() {
        home_dir().join("Pictures/Wallpapers")
    } else {
        target_dir.to_path_buf()
    };
    fs::create_dir_all(&dir).map_err(|e| format!("create wallpaper dir failed: {e}"))?;
    let ext = item
        .path
        .rsplit('.')
        .next()
        .filter(|e| e.len() <= 5)
        .unwrap_or("jpg");
    let dest = dir.join(format!("wallhaven-{}.{ext}", item.id));

    let resp = ureq::get(&item.path)
        .set("User-Agent", "AetherShell/2.0")
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut reader = resp.into_reader();
    let mut file = fs::File::create(&dest).map_err(|e| format!("create file failed: {e}"))?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("save wallpaper failed: {e}"))?;
    Ok(dest)
}

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
