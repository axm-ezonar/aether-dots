use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::color::{Rgb, rgb_to_oklch};
use crate::config::AetherConfig;
use crate::{aether_cache_dir, aether_state_dir, config_root, data_root, dotfiles_repo_dir, home_dir};

const PROTECTED_PROCS: &[&str] = &[
    "antigravity",
    "/opt/antigravity",
    ".gemini/antigravity",
    "language_server",
    "sidecar_sdk",
    "hyprland",
    "systemd",
    "dbus-broker",
    "dbus-daemon",
    "pipewire",
    "wireplumber",
    "polkit",
    "xdg-desktop-portal",
    "aether-shell",
];

pub fn is_protected_process(name: &str, cmdline: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let c = cmdline.to_ascii_lowercase();
    PROTECTED_PROCS
        .iter()
        .any(|pat| n.contains(pat) || c.contains(pat))
}

#[derive(Debug, Clone, Default)]
pub struct CpuTimes {
    pub total: u64,
    pub idle: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TelemetrySnapshot {
    pub cpu_percent: f64,
    pub ram_percent: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub temp_c: f64,
    pub brightness_percent: f64,
}

pub fn read_cpu_times() -> CpuTimes {
    let Ok(raw) = fs::read_to_string("/proc/stat") else {
        return CpuTimes::default();
    };
    let Some(first) = raw.lines().next() else {
        return CpuTimes::default();
    };
    let vals: Vec<u64> = first
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse::<u64>().ok())
        .collect();
    if vals.len() < 4 {
        return CpuTimes::default();
    }
    let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
    let total: u64 = vals.iter().sum();
    CpuTimes { total, idle }
}

pub fn read_telemetry(prev_cpu: &mut CpuTimes) -> TelemetrySnapshot {
    let cur = read_cpu_times();
    let dt = cur.total.saturating_sub(prev_cpu.total);
    let di = cur.idle.saturating_sub(prev_cpu.idle);
    let cpu_percent = if dt > 0 {
        ((dt.saturating_sub(di)) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    *prev_cpu = cur;

    let (ram_used_gb, ram_total_gb, ram_percent) = read_meminfo();
    let temp_c = read_cpu_temp();
    let brightness_percent = read_brightness_percent();

    TelemetrySnapshot {
        cpu_percent,
        ram_percent,
        ram_used_gb,
        ram_total_gb,
        temp_c,
        brightness_percent,
    }
}

fn read_meminfo() -> (f64, f64, f64) {
    let Ok(raw) = fs::read_to_string("/proc/meminfo") else {
        return (0.0, 1.0, 0.0);
    };
    let mut total_kb = 0.0f64;
    let mut avail_kb = 0.0f64;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0);
        }
    }
    if total_kb <= 0.0 {
        return (0.0, 1.0, 0.0);
    }
    let used_kb = (total_kb - avail_kb).max(0.0);
    let gb = 1024.0 * 1024.0;
    (used_kb / gb, total_kb / gb, (used_kb / total_kb * 100.0).clamp(0.0, 100.0))
}

fn read_cpu_temp() -> f64 {
    for idx in 0..16 {
        let base = format!("/sys/class/thermal/thermal_zone{idx}");
        let kind = fs::read_to_string(format!("{base}/type")).unwrap_or_default();
        if kind.trim() == "x86_pkg_temp"
            && let Ok(raw) = fs::read_to_string(format!("{base}/temp"))
            && let Ok(milli) = raw.trim().parse::<f64>()
        {
            return milli / 1000.0;
        }
    }
    if let Ok(raw) = fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")
        && let Ok(milli) = raw.trim().parse::<f64>()
    {
        return milli / 1000.0;
    }
    0.0
}

fn backlight_dir() -> Option<PathBuf> {
    let intel = PathBuf::from("/sys/class/backlight/intel_backlight");
    if intel.exists() {
        return Some(intel);
    }
    fs::read_dir("/sys/class/backlight")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .next()
}

pub fn read_brightness_percent() -> f64 {
    let Some(dir) = backlight_dir() else {
        return 100.0;
    };
    let cur = fs::read_to_string(dir.join("brightness"))
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(0.0);
    let max = fs::read_to_string(dir.join("max_brightness"))
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(100.0)
        .max(1.0);
    (cur / max * 100.0).clamp(0.0, 100.0)
}

pub fn set_brightness_percent(percent: f64) -> f64 {
    let p = percent.clamp(3.0, 100.0).round() as u32;
    let _ = Command::new("brightnessctl")
        .args(["set", &format!("{p}%")])
        .status();
    read_brightness_percent()
}

pub fn step_brightness(delta_percent: i32) -> f64 {
    let arg = if delta_percent >= 0 {
        format!("{delta_percent}%+")
    } else {
        format!("{}%-", -delta_percent)
    };
    let _ = Command::new("brightnessctl").args(["set", &arg]).status();
    read_brightness_percent()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEntry {
    pub pid: i32,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_mb: f64,
}

pub fn list_processes(limit: usize, sort_by_mem: bool) -> Vec<ProcessEntry> {
    let sort_flag = if sort_by_mem { "-rss" } else { "-%cpu" };
    let Ok(out) = Command::new("ps")
        .args([
            "-eo",
            "pid,comm,%cpu,rss,args",
            "--no-headers",
            "--sort",
            sort_flag,
        ])
        .output()
    else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let mut parts = line.split_whitespace();
        let Some(pid) = parts.next().and_then(|s| s.parse::<i32>().ok()) else {
            continue;
        };
        let Some(name) = parts.next() else {
            continue;
        };
        let cpu = parts
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let rss_kb = parts
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let cmdline: String = parts.collect::<Vec<_>>().join(" ");
        if is_protected_process(name, &cmdline) {
            continue;
        }
        rows.push(ProcessEntry {
            pid,
            name: name.to_string(),
            cpu_percent: cpu,
            mem_mb: rss_kb / 1024.0,
        });
        if rows.len() >= limit {
            break;
        }
    }
    rows
}

pub fn terminate_process(pid: i32) -> Result<(), String> {
    let comm = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
    let cmdline = fs::read_to_string(format!("/proc/{pid}/cmdline"))
        .unwrap_or_default()
        .replace('\0', " ");
    if is_protected_process(&comm, &cmdline) {
        return Err("Refused to terminate protected session process".to_string());
    }
    let res = unsafe { libc::kill(pid, libc::SIGTERM) };
    if res == 0 {
        Ok(())
    } else {
        Err(format!("failed to send SIGTERM to PID {pid}"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPack {
    pub name: String,
    pub path: PathBuf,
    pub is_hyprcursor: bool,
    pub is_xcursor: bool,
}

pub fn scan_cursor_packs() -> Vec<CursorPack> {
    let mut packs: HashMap<String, CursorPack> = HashMap::new();
    let roots = [
        PathBuf::from("/usr/share/icons"),
        home_dir().join(".icons"),
        data_root().join("icons"),
    ];
    for root in roots {
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let is_hypr = path.join("hyprcursors").is_dir() || path.join("manifest.hl").is_file();
            let is_x = path.join("cursors").is_dir();
            if !is_hypr && !is_x {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "default" {
                continue;
            }
            packs.entry(name.clone()).or_insert(CursorPack {
                name,
                path,
                is_hyprcursor: is_hypr,
                is_xcursor: is_x,
            });
        }
    }
    let mut out: Vec<CursorPack> = packs.into_values().collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub fn apply_cursor_theme(theme: &str, size: i32, sync_gtk_qt: bool) {
    crate::hyprland::set_cursor_theme(theme, size);

    let default_dir = home_dir().join(".icons/default");
    let _ = fs::create_dir_all(&default_dir);
    let _ = fs::write(
        default_dir.join("index.theme"),
        format!("[Icon Theme]\nName=Default\nInherits={theme}\n"),
    );

    if sync_gtk_qt {
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.interface", "cursor-theme", theme])
            .status();
        let _ = Command::new("gsettings")
            .args([
                "set",
                "org.gnome.desktop.interface",
                "cursor-size",
                &size.to_string(),
            ])
            .status();

        for dir_name in ["gtk-3.0", "gtk-4.0"] {
            let ini_path = config_root().join(dir_name).join("settings.ini");
            update_ini_key(&ini_path, "Settings", "gtk-cursor-theme-name", theme);
            update_ini_key(
                &ini_path,
                "Settings",
                "gtk-cursor-theme-size",
                &size.to_string(),
            );
        }
    }
}

pub struct CursorInstallable {
    pub id: &'static str,
    pub label: &'static str,
    pub url: &'static str,
}

pub const INSTALLABLE_CURSORS: &[CursorInstallable] = &[
    CursorInstallable {
        id: "Bibata-Modern-Classic",
        label: "Bibata Modern Classic",
        url: "https://github.com/ful1e5/Bibata_Cursor/releases/latest/download/Bibata-Modern-Classic.tar.xz",
    },
    CursorInstallable {
        id: "Bibata-Modern-Ice",
        label: "Bibata Modern Ice",
        url: "https://github.com/ful1e5/Bibata_Cursor/releases/latest/download/Bibata-Modern-Ice.tar.xz",
    },
    CursorInstallable {
        id: "phinger-cursors-dark",
        label: "Phinger Cursors Dark",
        url: "https://github.com/phisch/phinger-cursors/releases/latest/download/phinger-cursors-variants.tar.bz2",
    },
    CursorInstallable {
        id: "capitaine-cursors",
        label: "Capitaine Cursors",
        url: "https://github.com/keeferrourke/capitaine-cursors/releases/latest/download/capitaine-cursors-r4.tar.gz",
    },
    CursorInstallable {
        id: "BreezeX-Dark",
        label: "BreezeX Dark",
        url: "https://github.com/ful1e5/BreezeX_Cursor/releases/latest/download/BreezeX-Dark.tar.xz",
    },
    CursorInstallable {
        id: "BreezeX-RosePine-Linux",
        label: "Rose Pine Cursors",
        url: "https://github.com/rose-pine/cursor/releases/latest/download/BreezeX-RosePine-Linux.tar.xz",
    },
];

pub fn install_cursor_pack(id: &str) -> Result<String, String> {
    let pack = INSTALLABLE_CURSORS
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("unknown cursor pack: {id}"))?;
    let dest = data_root().join("icons");
    fs::create_dir_all(&dest).map_err(|e| format!("create icons dir failed: {e}"))?;
    let archive = aether_cache_dir().join(format!("{id}.tar"));
    let _ = fs::create_dir_all(aether_cache_dir());

    let resp = ureq::get(pack.url)
        .set("User-Agent", "AetherShell/2.0")
        .call()
        .map_err(|e| format!("download {} failed: {e}", pack.label))?;
    let mut reader = resp.into_reader();
    let mut file = fs::File::create(&archive).map_err(|e| format!("create archive failed: {e}"))?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("write archive failed: {e}"))?;

    let status = Command::new("tar")
        .args(["-xf", &archive.to_string_lossy(), "-C", &dest.to_string_lossy()])
        .status()
        .map_err(|e| format!("extract failed: {e}"))?;
    let _ = fs::remove_file(&archive);
    if status.success() {
        Ok(format!("Installed {}", pack.label))
    } else {
        Err(format!("tar extraction failed for {}", pack.label))
    }
}

pub fn scan_icon_themes() -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for root in [PathBuf::from("/usr/share/icons"), data_root().join("icons")] {
        let Ok(rd) = fs::read_dir(root) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.join("index.theme").is_file() && !p.join("cursors").is_dir() {
                set.insert(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    set.into_iter().collect()
}

pub fn apply_icon_theme(theme: &str) {
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "icon-theme", theme])
        .status();
    for dir_name in ["gtk-3.0", "gtk-4.0"] {
        let ini_path = config_root().join(dir_name).join("settings.ini");
        update_ini_key(&ini_path, "Settings", "gtk-icon-theme-name", theme);
    }
    for qt in ["qt5ct", "qt6ct"] {
        let conf_path = config_root().join(qt).join(format!("{qt}.conf"));
        if conf_path.is_file() {
            update_ini_key(&conf_path, "Appearance", "icon_theme", theme);
        }
    }
}

pub fn scan_fonts() -> Vec<String> {
    let Ok(out) = Command::new("fc-list").args([":", "family"]).output() else {
        return vec![
            "Inter".to_string(),
            "JetBrainsMono Nerd Font".to_string(),
        ];
    };
    let mut set = std::collections::BTreeSet::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        for fam in line.split(',') {
            let trimmed = fam.trim();
            if !trimmed.is_empty() {
                set.insert(trimmed.to_string());
            }
        }
    }
    set.into_iter().collect()
}

pub fn update_ini_key(path: &Path, section: &str, key: &str, value: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing = fs::read_to_string(path).unwrap_or_else(|_| format!("[{section}]\n"));
    let mut lines: Vec<String> = existing.lines().map(ToOwned::to_owned).collect();
    let prefix = format!("{key}=");
    let mut replaced = false;
    for line in &mut lines {
        if line.trim_start().starts_with(&prefix) {
            *line = format!("{key}={value}");
            replaced = true;
            break;
        }
    }
    if !replaced {
        lines.push(format!("{key}={value}"));
    }
    let _ = fs::write(path, format!("{}\n", lines.join("\n")));
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WeatherDay {
    pub date: String,
    pub temp_max: f64,
    pub temp_min: f64,
    pub code: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WeatherData {
    pub location: String,
    pub temp: f64,
    pub apparent: f64,
    pub wind_kph: f64,
    pub condition: String,
    pub forecast: Vec<WeatherDay>,
}

pub fn weather_code_label(code: i32) -> &'static str {
    match code {
        0 => "Clear",
        1..=3 => "Partly Cloudy",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Showers",
        95..=99 => "Thunderstorm",
        _ => "Fair",
    }
}

pub fn fetch_weather(location: &str, lat: f64, lon: f64, units: &str) -> Result<WeatherData, String> {
    let unit_param = if units == "fahrenheit" {
        "&temperature_unit=fahrenheit"
    } else {
        ""
    };
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto{unit_param}"
    );
    let val: serde_json::Value = ureq::get(&url)
        .set("User-Agent", "AetherShell/2.0")
        .call()
        .map_err(|e| format!("weather request failed: {e}"))?
        .into_json()
        .map_err(|e| format!("weather parse failed: {e}"))?;

    let temp = val
        .pointer("/current/temperature_2m")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let apparent = val
        .pointer("/current/apparent_temperature")
        .and_then(|v| v.as_f64())
        .unwrap_or(temp);
    let wind_kph = val
        .pointer("/current/wind_speed_10m")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let code = val
        .pointer("/current/weather_code")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;

    let mut forecast = Vec::new();
    let dates = val.pointer("/daily/time").and_then(|v| v.as_array());
    let highs = val
        .pointer("/daily/temperature_2m_max")
        .and_then(|v| v.as_array());
    let lows = val
        .pointer("/daily/temperature_2m_min")
        .and_then(|v| v.as_array());
    let codes = val
        .pointer("/daily/weather_code")
        .and_then(|v| v.as_array());

    if let (Some(d), Some(hi), Some(lo), Some(co)) = (dates, highs, lows, codes) {
        for (i, day_val) in d.iter().enumerate().take(5) {
            forecast.push(WeatherDay {
                date: day_val.as_str().unwrap_or_default().to_string(),
                temp_max: hi.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0),
                temp_min: lo.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0),
                code: co.get(i).and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            });
        }
    }

    Ok(WeatherData {
        location: location.to_string(),
        temp,
        apparent,
        wind_kph,
        condition: weather_code_label(code).to_string(),
        forecast,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    pub launch_count: u32,
}

pub fn scan_desktop_apps() -> Vec<DesktopApp> {
    let counts = load_app_frequency();
    let mut map: HashMap<String, DesktopApp> = HashMap::new();
    let dirs = [
        PathBuf::from("/usr/share/applications"),
        data_root().join("applications"),
    ];
    for dir in dirs {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            let mut in_entry = false;
            let mut name = String::new();
            let mut comment = String::new();
            let mut exec = String::new();
            let mut icon = String::new();
            let mut no_display = false;
            for line in raw.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    in_entry = t == "[Desktop Entry]";
                    continue;
                }
                if !in_entry {
                    continue;
                }
                if let Some(v) = t.strip_prefix("Name=") {
                    if name.is_empty() {
                        name = v.to_string();
                    }
                } else if let Some(v) = t.strip_prefix("Comment=") {
                    if comment.is_empty() {
                        comment = v.to_string();
                    }
                } else if let Some(v) = t.strip_prefix("Exec=") {
                    exec = clean_desktop_exec(v);
                } else if let Some(v) = t.strip_prefix("Icon=") {
                    icon = v.to_string();
                } else if t == "NoDisplay=true" || t == "Hidden=true" {
                    no_display = true;
                }
            }
            if no_display || name.is_empty() || exec.is_empty() {
                continue;
            }
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&name)
                .to_string();
            let launch_count = counts.get(&id).copied().unwrap_or(0);
            map.insert(
                id.clone(),
                DesktopApp {
                    id,
                    name,
                    comment,
                    exec,
                    icon,
                    launch_count,
                },
            );
        }
    }
    let mut apps: Vec<DesktopApp> = map.into_values().collect();
    apps.sort_by(|a, b| {
        b.launch_count
            .cmp(&a.launch_count)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    apps
}

fn clean_desktop_exec(raw: &str) -> String {
    raw.split_whitespace()
        .filter(|tok| !tok.starts_with('%'))
        .collect::<Vec<_>>()
        .join(" ")
}

fn load_app_frequency() -> HashMap<String, u32> {
    let path = aether_state_dir().join("app_freq.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn record_app_launch(app_id: &str) {
    let mut map = load_app_frequency();
    *map.entry(app_id.to_string()).or_insert(0) += 1;
    let dir = aether_state_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(raw) = serde_json::to_string_pretty(&map) {
        let _ = fs::write(dir.join("app_freq.json"), raw);
    }
}

pub fn eval_math_expr(expr: &str) -> Option<f64> {
    let tokens = tokenize_math(expr)?;
    let mut pos = 0;
    let val = parse_add_sub(&tokens, &mut pos)?;
    if pos == tokens.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
enum MathTok {
    Num(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Pow,
    LParen,
    RParen,
}

fn tokenize_math(expr: &str) -> Option<Vec<MathTok>> {
    let mut out = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num: f64 = chars[start..i].iter().collect::<String>().parse().ok()?;
            out.push(MathTok::Num(num));
            continue;
        }
        match c {
            '+' => out.push(MathTok::Plus),
            '-' => out.push(MathTok::Minus),
            '*' => out.push(MathTok::Mul),
            '/' => out.push(MathTok::Div),
            '^' => out.push(MathTok::Pow),
            '(' => out.push(MathTok::LParen),
            ')' => out.push(MathTok::RParen),
            _ => return None,
        }
        i += 1;
    }
    Some(out)
}

fn parse_add_sub(toks: &[MathTok], pos: &mut usize) -> Option<f64> {
    let mut left = parse_mul_div(toks, pos)?;
    while *pos < toks.len() {
        match toks[*pos] {
            MathTok::Plus => {
                *pos += 1;
                left += parse_mul_div(toks, pos)?;
            }
            MathTok::Minus => {
                *pos += 1;
                left -= parse_mul_div(toks, pos)?;
            }
            _ => break,
        }
    }
    Some(left)
}

fn parse_mul_div(toks: &[MathTok], pos: &mut usize) -> Option<f64> {
    let mut left = parse_pow(toks, pos)?;
    while *pos < toks.len() {
        match toks[*pos] {
            MathTok::Mul => {
                *pos += 1;
                left *= parse_pow(toks, pos)?;
            }
            MathTok::Div => {
                *pos += 1;
                let rhs = parse_pow(toks, pos)?;
                if rhs.abs() < 1e-12 {
                    return None;
                }
                left /= rhs;
            }
            _ => break,
        }
    }
    Some(left)
}

fn parse_pow(toks: &[MathTok], pos: &mut usize) -> Option<f64> {
    let base = parse_unary(toks, pos)?;
    if *pos < toks.len() && matches!(toks[*pos], MathTok::Pow) {
        *pos += 1;
        let exp = parse_pow(toks, pos)?;
        return Some(base.powf(exp));
    }
    Some(base)
}

fn parse_unary(toks: &[MathTok], pos: &mut usize) -> Option<f64> {
    if *pos >= toks.len() {
        return None;
    }
    match toks[*pos] {
        MathTok::Minus => {
            *pos += 1;
            Some(-parse_unary(toks, pos)?)
        }
        MathTok::Plus => {
            *pos += 1;
            parse_unary(toks, pos)
        }
        MathTok::LParen => {
            *pos += 1;
            let v = parse_add_sub(toks, pos)?;
            if *pos < toks.len() && matches!(toks[*pos], MathTok::RParen) {
                *pos += 1;
                Some(v)
            } else {
                None
            }
        }
        MathTok::Num(n) => {
            *pos += 1;
            Some(n)
        }
        _ => None,
    }
}

pub fn search_files_fd(query: &str, limit: usize) -> Vec<String> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let Ok(out) = Command::new("fd")
        .args([
            "--max-results",
            &limit.to_string(),
            "--hidden",
            "--exclude",
            ".git",
            "--exclude",
            "target",
            "--exclude",
            "node_modules",
            q,
            &home_dir().to_string_lossy(),
        ])
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(ToOwned::to_owned)
        .collect()
}

pub const TECHNICAL_SYMBOLS: &[(&str, &str)] = &[
    ("->", "Right arrow"),
    ("<-", "Left arrow"),
    ("=>", "Fat arrow"),
    ("...", "Ellipsis"),
    ("\u{2192}", "Unicode right arrow"),
    ("\u{2190}", "Unicode left arrow"),
    ("\u{2191}", "Unicode up arrow"),
    ("\u{2193}", "Unicode down arrow"),
    ("\u{21D2}", "Double right arrow"),
    ("\u{2260}", "Not equal"),
    ("\u{2264}", "Less than or equal"),
    ("\u{2265}", "Greater than or equal"),
    ("\u{00B1}", "Plus-minus"),
    ("\u{00D7}", "Multiply"),
    ("\u{00F7}", "Divide"),
    ("\u{00B0}", "Degree"),
    ("\u{03BB}", "Lambda"),
    ("\u{03C0}", "Pi"),
    ("\u{03A3}", "Sigma"),
    ("\u{0394}", "Delta"),
    ("\u{221E}", "Infinity"),
    ("\u{2713}", "Check mark"),
    ("\u{2022}", "Bullet"),
    ("\u{2318}", "Command key"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipEntry {
    pub raw_line: String,
    pub id: String,
    pub preview: String,
    pub is_image: bool,
    pub image_thumb: Option<PathBuf>,
}

pub fn list_clipboard(limit: usize) -> Vec<ClipEntry> {
    let Ok(out) = Command::new("cliphist").arg("list").output() else {
        return Vec::new();
    };
    let thumbs_dir = aether_cache_dir().join("clip-thumbs");
    let _ = fs::create_dir_all(&thumbs_dir);

    let mut entries = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines().take(limit) {
        let Some((id, preview)) = line.split_once('\t') else {
            continue;
        };
        let is_image = preview.starts_with("[[ binary data");
        let image_thumb = if is_image {
            let p = thumbs_dir.join(format!("{id}.png"));
            if !p.is_file()
                && let Ok(mut child) = Command::new("cliphist")
                    .arg("decode")
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = std::io::Write::write_all(&mut stdin, line.as_bytes());
                }
                if let Ok(decoded) = child.wait_with_output()
                    && decoded.status.success()
                    && !decoded.stdout.is_empty()
                {
                    let _ = fs::write(&p, &decoded.stdout);
                }
            }
            p.is_file().then_some(p)
        } else {
            None
        };
        entries.push(ClipEntry {
            raw_line: line.to_string(),
            id: id.to_string(),
            preview: preview.to_string(),
            is_image,
            image_thumb,
        });
    }
    entries
}

pub fn copy_clip_entry(raw_line: &str) {
    if let Ok(mut dec) = Command::new("cliphist")
        .arg("decode")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = dec.stdin.take() {
            let _ = std::io::Write::write_all(&mut stdin, raw_line.as_bytes());
        }
        if let Ok(out) = dec.wait_with_output()
            && out.status.success()
            && let Ok(mut cp) = Command::new("wl-copy")
                .stdin(std::process::Stdio::piped())
                .spawn()
        {
            if let Some(mut stdin) = cp.stdin.take() {
                let _ = std::io::Write::write_all(&mut stdin, &out.stdout);
            }
            let _ = cp.wait();
        }
    }
}

pub fn copy_text(text: &str) {
    if let Ok(mut cp) = Command::new("wl-copy")
        .stdin(std::process::Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = cp.stdin.take() {
            let _ = std::io::Write::write_all(&mut stdin, text.as_bytes());
        }
        let _ = cp.wait();
    }
}

pub fn delete_clip_entry(raw_line: &str) {
    if let Ok(mut child) = Command::new("cliphist")
        .arg("delete")
        .stdin(std::process::Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = std::io::Write::write_all(&mut stdin, raw_line.as_bytes());
        }
        let _ = child.wait();
    }
}

pub fn clear_clipboard() {
    let _ = Command::new("cliphist").arg("wipe").status();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PickedColor {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
}

pub fn run_color_picker() -> Result<PickedColor, String> {
    let out = Command::new("hyprpicker")
        .args(["-a", "-f", "hex"])
        .output()
        .map_err(|e| format!("hyprpicker launch failed: {e}"))?;
    if !out.status.success() {
        return Err("color pick cancelled".to_string());
    }
    let hex = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let rgb = Rgb::from_hex(&hex).ok_or_else(|| "invalid picked color".to_string())?;
    let (h, s, l) = rgb.to_hsl();
    let ok = rgb_to_oklch(rgb);
    let picked = PickedColor {
        hex: rgb.to_hex(),
        rgb: format!("rgb({}, {}, {})", rgb.r, rgb.g, rgb.b),
        hsl: format!("hsl({h:.0}, {s:.0}%, {l:.0}%)"),
        oklch: format!("oklch({:.2} {:.3} {:.0})", ok.l, ok.c, ok.h),
    };
    save_color_history(&picked);
    Ok(picked)
}

pub fn load_color_history() -> Vec<PickedColor> {
    let path = aether_state_dir().join("color_history.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_color_history(entry: &PickedColor) {
    let mut list = load_color_history();
    list.retain(|e| e.hex != entry.hex);
    list.insert(0, entry.clone());
    list.truncate(16);
    let dir = aether_state_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(raw) = serde_json::to_string_pretty(&list) {
        let _ = fs::write(dir.join("color_history.json"), raw);
    }
}

pub fn run_screen_ocr() -> Result<String, String> {
    let slurp = Command::new("slurp")
        .output()
        .map_err(|e| format!("slurp failed: {e}"))?;
    if !slurp.status.success() {
        return Err("OCR selection cancelled".to_string());
    }
    let geom = String::from_utf8_lossy(&slurp.stdout).trim().to_string();
    let tmp = aether_cache_dir().join("ocr-capture.png");
    let _ = fs::create_dir_all(aether_cache_dir());
    let grim = Command::new("grim")
        .args(["-g", &geom, &tmp.to_string_lossy()])
        .status()
        .map_err(|e| format!("grim failed: {e}"))?;
    if !grim.success() {
        return Err("screen capture failed".to_string());
    }
    let tess = Command::new("tesseract")
        .args([&tmp.to_string_lossy(), "stdout", "-l", "eng", "--psm", "6"])
        .output()
        .map_err(|e| format!("tesseract failed: {e}"))?;
    let _ = fs::remove_file(&tmp);
    let text = String::from_utf8_lossy(&tess.stdout).trim().to_string();
    if text.is_empty() {
        return Err("No text detected in selected region".to_string());
    }
    copy_text(&text);
    Ok(text)
}

pub fn take_screenshot(mode: &str, edit: bool) -> Result<PathBuf, String> {
    let dir = home_dir().join("Pictures/Screenshots");
    fs::create_dir_all(&dir).map_err(|e| format!("create screenshots dir failed: {e}"))?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = dir.join(format!("aether-{stamp}.png"));

    let status = if mode == "region" {
        let slurp = Command::new("slurp")
            .output()
            .map_err(|e| format!("slurp failed: {e}"))?;
        if !slurp.status.success() {
            return Err("screenshot cancelled".to_string());
        }
        let geom = String::from_utf8_lossy(&slurp.stdout).trim().to_string();
        Command::new("grim")
            .args(["-g", &geom, &dest.to_string_lossy()])
            .status()
            .map_err(|e| format!("grim failed: {e}"))?
    } else {
        Command::new("grim")
            .arg(&dest)
            .status()
            .map_err(|e| format!("grim failed: {e}"))?
    };

    if !status.success() {
        return Err("grim failed".to_string());
    }

    if let Ok(bytes) = fs::read(&dest)
        && let Ok(mut cp) = Command::new("wl-copy")
            .args(["--type", "image/png"])
            .stdin(std::process::Stdio::piped())
            .spawn()
    {
        if let Some(mut stdin) = cp.stdin.take() {
            let _ = std::io::Write::write_all(&mut stdin, &bytes);
        }
        let _ = cp.wait();
    }

    if edit {
        let _ = Command::new("satty")
            .args(["-f", &dest.to_string_lossy()])
            .spawn();
    }
    Ok(dest)
}

pub fn is_recording() -> bool {
    Command::new("pgrep")
        .args(["-x", "wf-recorder"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn toggle_recording(with_audio: bool) -> Result<bool, String> {
    if is_recording() {
        let _ = Command::new("pkill")
            .args(["-INT", "-x", "wf-recorder"])
            .status();
        return Ok(false);
    }
    let dir = home_dir().join("Videos/Recordings");
    fs::create_dir_all(&dir).map_err(|e| format!("create recordings dir failed: {e}"))?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = dir.join(format!("aether-{stamp}.mp4"));
    let mut cmd = Command::new("wf-recorder");
    if with_audio {
        cmd.arg("--audio");
    }
    cmd.args(["-f", &dest.to_string_lossy()]);
    cmd.spawn().map_err(|e| format!("wf-recorder failed: {e}"))?;
    Ok(true)
}

pub fn set_night_light(enabled: bool, temp: i32) {
    let _ = Command::new("pkill").args(["-x", "hyprsunset"]).status();
    if enabled {
        let clamped = temp.clamp(2200, 6500);
        let _ = crate::hyprland::exec_cmd(&format!("hyprsunset -t {clamped}"));
    }
}

pub fn set_power_profile(profile: &str) {
    let _ = Command::new("powerprofilesctl")
        .args(["set", profile])
        .status();
}

pub fn get_power_profile() -> String {
    Command::new("powerprofilesctl")
        .arg("get")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "balanced".to_string())
}

pub fn apply_terminal_configs(cfg: &AetherConfig) {
    let conf = config_root();
    let t = &cfg.terminal;

    let kitty_dir = conf.join("kitty");
    let _ = fs::create_dir_all(&kitty_dir);
    let kitty_conf = format!(
        "include colors.conf\nfont_family {}\nfont_size {:.1}\nbackground_opacity {:.2}\nbackground_blur {}\nwindow_padding_width {}\ncursor_shape {}\ncursor_blink_interval {}\ncursor_trail {}\nconfirm_os_window_close 0\nenable_audio_bell no\n",
        t.font_family,
        t.font_size,
        t.background_opacity,
        if t.background_blur { 1 } else { 0 },
        t.window_padding,
        t.cursor_shape,
        if t.cursor_blink { 0.5 } else { 0.0 },
        if t.cursor_trail { 2 } else { 0 },
    );
    let _ = fs::write(kitty_dir.join("kitty.conf"), kitty_conf);

    let ghostty_dir = conf.join("ghostty");
    let _ = fs::create_dir_all(&ghostty_dir);
    let ghostty_conf = format!(
        "config-file = colors.conf\nfont-family = {}\nfont-size = {:.1}\nbackground-opacity = {:.2}\nbackground-blur = {}\nwindow-padding-x = {}\nwindow-padding-y = {}\ncursor-style = {}\ncursor-style-blink = {}\n",
        t.font_family,
        t.font_size,
        t.background_opacity,
        t.background_blur,
        t.window_padding,
        t.window_padding,
        match t.cursor_shape.as_str() {
            "beam" => "bar",
            other => other,
        },
        t.cursor_blink,
    );
    let _ = fs::write(ghostty_dir.join("config"), ghostty_conf);

    let starship_path = conf.join("starship.toml");
    let starship_body = match t.starship_preset.as_str() {
        "powerline" => "format = \"[ $directory ](bg:blue fg:black)[ $git_branch ](bg:purple fg:black) $character\"\n[character]\nsuccess_symbol = \"[>](bold green)\"\nerror_symbol = \"[>](bold red)\"\n",
        "pure" => "format = \"$directory$git_branch$line_break$character\"\n[character]\nsuccess_symbol = \"[>](purple)\"\nerror_symbol = \"[>](red)\"\n",
        _ => "add_newline = false\nformat = \"$directory$git_branch$character\"\n[directory]\ntruncation_length = 3\nstyle = \"bold cyan\"\n[character]\nsuccess_symbol = \"[>](bold green) \"\nerror_symbol = \"[>](bold red) \"\n",
    };
    let _ = fs::write(&starship_path, starship_body);

    let ff_dir = conf.join("fastfetch");
    let _ = fs::create_dir_all(&ff_dir);
    let mut modules = vec![
        "\"title\"",
        "\"separator\"",
        "\"os\"",
        "\"kernel\"",
        "\"wm\"",
        "\"shell\"",
        "\"cpu\"",
        "\"memory\"",
    ];
    if t.fastfetch_show_battery {
        modules.push("\"battery\"");
    }
    if t.fastfetch_show_colors {
        modules.push("\"colors\"");
    }
    let ff_json = format!(
        "{{\n  \"logo\": {{ \"source\": \"{}\" }},\n  \"modules\": [{}]\n}}\n",
        t.fastfetch_art,
        modules.join(", ")
    );
    let _ = fs::write(ff_dir.join("config.jsonc"), ff_json);
}

pub fn apply_hypridle_config(cfg: &AetherConfig) {
    let l = &cfg.lockscreen;
    let body = format!(
        "general {{\n    lock_cmd = aether ipc lock\n    before_sleep_cmd = aether ipc lock\n    after_sleep_cmd = hyprctl dispatch dpms on\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = brightnessctl -s set 15%\n    on-resume = brightnessctl -r\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = aether ipc lock\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = hyprctl dispatch dpms off\n    on-resume = hyprctl dispatch dpms on\n}}\n",
        l.idle_dim_ac_sec, l.idle_lock_ac_sec, l.idle_dpms_ac_sec
    );
    let path = config_root().join("hypr/hypridle.conf");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&path, body);
}

pub fn dotfiles_git_status() -> (String, Vec<String>) {
    let repo = dotfiles_repo_dir();
    let branch = Command::new("git")
        .args(["-C", &repo.to_string_lossy(), "rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "main".to_string());
    let files = Command::new("git")
        .args(["-C", &repo.to_string_lossy(), "status", "--short"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    (branch, files)
}
