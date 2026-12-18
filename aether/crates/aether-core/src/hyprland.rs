use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream as AsyncUnixStream;
use tokio::sync::mpsc;

use crate::config::AetherConfig;
use crate::config_root;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyprWindow {
    pub address: String,
    pub class: String,
    pub initial_class: String,
    pub title: String,
    pub workspace_id: i32,
    pub workspace_name: String,
    pub floating: bool,
    pub fullscreen: bool,
    pub pid: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HyprWorkspace {
    pub id: i32,
    pub name: String,
    pub windows: Vec<HyprWindow>,
    pub active: bool,
    pub has_fullscreen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HyprSnapshot {
    pub active_workspace_id: i32,
    pub active_window_title: String,
    pub active_window_class: String,
    pub active_window_address: String,
    pub has_fullscreen: bool,
    pub workspaces: Vec<HyprWorkspace>,
    pub all_windows: Vec<HyprWindow>,
    pub monitor_name: String,
    pub monitor_width: i32,
    pub monitor_height: i32,
}

#[derive(Debug, Clone)]
pub enum HyprEvent {
    WorkspaceChanged,
    WindowChanged,
    FullscreenChanged(bool),
    ConfigReloaded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindEntry {
    pub combo: String,
    pub description: String,
    pub action: String,
}

#[derive(Debug, Clone, Default)]
pub struct SavedVisualState {
    pub blur_enabled: bool,
    pub animations_enabled: bool,
    pub gaps_in: i32,
    pub gaps_out: i32,
    pub rounding: i32,
    pub shadows_enabled: bool,
}

fn hypr_socket_path(name: &str) -> Option<PathBuf> {
    let sig = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let xdg = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    let primary = PathBuf::from(&xdg).join("hypr").join(&sig).join(name);
    if primary.exists() {
        return Some(primary);
    }
    let legacy = PathBuf::from("/tmp/hypr").join(&sig).join(name);
    if legacy.exists() {
        return Some(legacy);
    }
    None
}

pub fn is_lua_mode() -> bool {
    config_root().join("hypr/hyprland.lua").exists()
}

pub fn send_socket_command(cmd: &str) -> Result<String, String> {
    let path = hypr_socket_path(".socket.sock")
        .ok_or_else(|| "Hyprland command socket not found".to_string())?;
    let mut stream = StdUnixStream::connect(&path)
        .map_err(|e| format!("connect hypr socket failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    stream
        .write_all(cmd.as_bytes())
        .map_err(|e| format!("write hypr socket failed: {e}"))?;
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|e| format!("read hypr socket failed: {e}"))?;
    Ok(response)
}

fn escape_lua_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn eval_lua(script: &str) -> Result<String, String> {
    send_socket_command(&format!("eval {script}"))
}

pub fn exec_cmd(cmd: &str) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(cmd);
        eval_lua(&format!("hl.exec_cmd(\"{escaped}\")"))?;
    } else {
        send_socket_command(&format!("dispatch exec {cmd}"))?;
    }
    Ok(())
}

pub fn focus_workspace(target: &str) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(target);
        eval_lua(&format!(
            "hl.dispatch(hl.dsp.focus({{ workspace = \"{escaped}\" }}))"
        ))?;
    } else {
        send_socket_command(&format!("dispatch workspace {target}"))?;
    }
    Ok(())
}

pub fn focus_window(address: &str) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(address);
        eval_lua(&format!(
            "hl.dispatch(hl.dsp.focus({{ window = \"address:{escaped}\" }}))"
        ))?;
    } else {
        send_socket_command(&format!("dispatch focuswindow address:{address}"))?;
    }
    Ok(())
}

pub fn move_window_to_workspace(address: &str, workspace_id: i32) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(address);
        eval_lua(&format!(
            "hl.dispatch(hl.dsp.window.move({{ window = \"address:{escaped}\", workspace = \"{workspace_id}\", silent = true }}))"
        ))?;
    } else {
        send_socket_command(&format!(
            "dispatch movetoworkspacesilent {workspace_id},address:{address}"
        ))?;
    }
    Ok(())
}

pub fn close_window(address: &str) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(address);
        eval_lua(&format!(
            "hl.dispatch(hl.dsp.window.close({{ window = \"address:{escaped}\" }}))"
        ))?;
    } else {
        send_socket_command(&format!("dispatch closewindow address:{address}"))?;
    }
    Ok(())
}

pub fn toggle_special_workspace(name: &str) -> Result<(), String> {
    if is_lua_mode() {
        let escaped = escape_lua_str(name);
        eval_lua(&format!(
            "hl.dispatch(hl.dsp.workspace.toggle_special(\"{escaped}\"))"
        ))?;
    } else {
        send_socket_command(&format!("dispatch togglespecialworkspace {name}"))?;
    }
    Ok(())
}

pub fn set_cursor_zoom(factor: f64) -> Result<(), String> {
    let clamped = factor.clamp(1.0, 6.0);
    if is_lua_mode() {
        eval_lua(&format!(
            "hl.config({{ cursor = {{ zoom_factor = {clamped:.3} }} }})"
        ))?;
    } else {
        send_socket_command(&format!("keyword cursor:zoom_factor {clamped:.3}"))?;
    }
    Ok(())
}

pub fn get_cursor_zoom() -> f64 {
    if let Ok(raw) = send_socket_command("j/getoption cursor:zoom_factor")
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(f) = val.get("float").and_then(|v| v.as_f64())
    {
        return f.max(1.0);
    }
    1.0
}

pub fn set_cursor_theme(theme: &str, size: i32) {
    let _ = send_socket_command(&format!("setcursor {theme} {size}"));
}

pub fn apply_border_colors(active1: &str, active2: &str, inactive: &str, angle: i32) {
    if is_lua_mode() {
        let _ = eval_lua(&format!(
            "hl.config({{ general = {{ col = {{ active_border = {{ colors = {{ \"{active1}\", \"{active2}\" }}, angle = {angle} }}, inactive_border = \"{inactive}\" }} }} }})"
        ));
    } else {
        let _ = send_socket_command(&format!(
            "keyword general:col.active_border {active1} {active2} {angle}deg"
        ));
        let _ = send_socket_command(&format!("keyword general:col.inactive_border {inactive}"));
    }
}

pub fn apply_screen_shader(shader_name: &str) -> Result<(), String> {
    let shaders_dir = config_root().join("hypr/shaders");
    let shader_path = match shader_name {
        "normal" | "none" | "" => String::new(),
        name => {
            let file = shaders_dir.join(format!("{name}.glsl"));
            if file.is_file() {
                file.to_string_lossy().into_owned()
            } else {
                String::new()
            }
        }
    };

    if is_lua_mode() {
        let escaped = escape_lua_str(&shader_path);
        eval_lua(&format!(
            "hl.config({{ decoration = {{ screen_shader = \"{escaped}\" }} }})"
        ))?;
    } else if shader_path.is_empty() {
        send_socket_command("keyword decoration:screen_shader [[EMPTY]]")?;
    } else {
        send_socket_command(&format!("keyword decoration:screen_shader {shader_path}"))?;
    }

    let lua_file = config_root().join("hypr/lua.d/shaders.lua");
    if let Some(p) = lua_file.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::write(
        &lua_file,
        format!(
            "hl.config({{ decoration = {{ screen_shader = \"{}\" }} }})\n",
            escape_lua_str(&shader_path)
        ),
    );
    Ok(())
}

pub fn apply_runtime_settings(cfg: &AetherConfig) {
    let blur_size = if cfg.animations.uhd620_guard {
        cfg.glass.blur_size.clamp(1, 6)
    } else {
        cfg.glass.blur_size.clamp(1, 14)
    };
    let blur_passes = if cfg.animations.uhd620_guard {
        cfg.glass.blur_passes.clamp(1, 2)
    } else {
        cfg.glass.blur_passes.clamp(1, 4)
    };
    let anim_enabled = cfg.animations.curve_preset != "disabled";
    let kb_options = match cfg.input.capslock_remap.as_str() {
        "escape" => "caps:escape",
        "ctrl" => "caps:ctrl_modifier",
        "super" => "caps:super",
        _ => "",
    };

    if is_lua_mode() {
        let script = format!(
            "hl.config({{\
                general = {{ layout = \"{}\", gaps_in = {}, gaps_out = {}, border_size = {} }},\
                decoration = {{\
                    rounding = {},\
                    shadow = {{ enabled = {} }},\
                    blur = {{ enabled = {}, size = {}, passes = {}, noise = {:.3}, vibrancy = {:.3}, new_optimizations = true, xray = false }}\
                }},\
                animations = {{ enabled = {} }},\
                cursor = {{ inactive_timeout = {:.1} }},\
                input = {{\
                    sensitivity = {:.2},\
                    repeat_rate = {},\
                    repeat_delay = {},\
                    kb_options = \"{}\",\
                    follow_mouse = {},\
                    touchpad = {{ natural_scroll = {}, tap_to_click = {} }}\
                }}\
            }})",
            escape_lua_str(&cfg.hyprland.layout),
            cfg.hyprland.gaps_in,
            cfg.hyprland.gaps_out,
            cfg.hyprland.border_size,
            cfg.theme.corner_radius,
            cfg.hyprland.drop_shadows,
            cfg.glass.blur_enabled,
            blur_size,
            blur_passes,
            cfg.glass.blur_noise,
            cfg.glass.blur_vibrancy,
            anim_enabled,
            cfg.cursor.inactive_timeout,
            cfg.input.touchpad_sensitivity,
            cfg.input.kb_repeat_rate,
            cfg.input.kb_repeat_delay,
            kb_options,
            cfg.hyprland.follow_mouse,
            cfg.input.natural_scroll,
            cfg.input.tap_to_click,
        );
        let _ = eval_lua(&script);
    } else {
        let batch = format!(
            "[[BATCH]]keyword general:layout {};keyword general:gaps_in {};keyword general:gaps_out {};keyword general:border_size {};keyword decoration:rounding {};keyword decoration:shadow:enabled {};keyword decoration:blur:enabled {};keyword decoration:blur:size {};keyword decoration:blur:passes {};keyword animations:enabled {};keyword input:sensitivity {:.2};keyword input:repeat_rate {};keyword input:repeat_delay {};keyword input:follow_mouse {};keyword input:touchpad:natural_scroll {};keyword input:touchpad:tap_to_click {}",
            cfg.hyprland.layout,
            cfg.hyprland.gaps_in,
            cfg.hyprland.gaps_out,
            cfg.hyprland.border_size,
            cfg.theme.corner_radius,
            cfg.hyprland.drop_shadows,
            cfg.glass.blur_enabled,
            blur_size,
            blur_passes,
            anim_enabled,
            cfg.input.touchpad_sensitivity,
            cfg.input.kb_repeat_rate,
            cfg.input.kb_repeat_delay,
            cfg.hyprland.follow_mouse,
            cfg.input.natural_scroll,
            cfg.input.tap_to_click,
        );
        let _ = send_socket_command(&batch);
    }
}

pub fn apply_game_mode(enable: bool, cfg: &AetherConfig, saved: &mut Option<SavedVisualState>) {
    if enable {
        if saved.is_none() {
            *saved = Some(SavedVisualState {
                blur_enabled: cfg.glass.blur_enabled,
                animations_enabled: cfg.animations.curve_preset != "disabled",
                gaps_in: cfg.hyprland.gaps_in,
                gaps_out: cfg.hyprland.gaps_out,
                rounding: cfg.theme.corner_radius,
                shadows_enabled: cfg.hyprland.drop_shadows,
            });
        }
        let blur = !cfg.power.game_mode_disable_blur && cfg.glass.blur_enabled;
        let anim = !cfg.power.game_mode_disable_animations;
        let gaps_in = if cfg.power.game_mode_disable_gaps {
            0
        } else {
            cfg.hyprland.gaps_in
        };
        let gaps_out = if cfg.power.game_mode_disable_gaps {
            0
        } else {
            cfg.hyprland.gaps_out
        };
        if is_lua_mode() {
            let _ = eval_lua(&format!(
                "hl.config({{ general = {{ gaps_in = {gaps_in}, gaps_out = {gaps_out} }}, decoration = {{ rounding = 0, shadow = {{ enabled = false }}, blur = {{ enabled = {blur} }} }}, animations = {{ enabled = {anim} }} }})"
            ));
        } else {
            let _ = send_socket_command(&format!(
                "[[BATCH]]keyword general:gaps_in {gaps_in};keyword general:gaps_out {gaps_out};keyword decoration:rounding 0;keyword decoration:shadow:enabled false;keyword decoration:blur:enabled {blur};keyword animations:enabled {anim}"
            ));
        }
    } else if let Some(prev) = saved.take() {
        if is_lua_mode() {
            let _ = eval_lua(&format!(
                "hl.config({{ general = {{ gaps_in = {}, gaps_out = {} }}, decoration = {{ rounding = {}, shadow = {{ enabled = {} }}, blur = {{ enabled = {} }} }}, animations = {{ enabled = {} }} }})",
                prev.gaps_in,
                prev.gaps_out,
                prev.rounding,
                prev.shadows_enabled,
                prev.blur_enabled,
                prev.animations_enabled
            ));
        } else {
            let _ = send_socket_command(&format!(
                "[[BATCH]]keyword general:gaps_in {};keyword general:gaps_out {};keyword decoration:rounding {};keyword decoration:shadow:enabled {};keyword decoration:blur:enabled {};keyword animations:enabled {}",
                prev.gaps_in,
                prev.gaps_out,
                prev.rounding,
                prev.shadows_enabled,
                prev.blur_enabled,
                prev.animations_enabled
            ));
        }
    } else {
        apply_runtime_settings(cfg);
    }
}

pub fn query_snapshot(hide_empty: bool) -> HyprSnapshot {
    let mut snap = HyprSnapshot {
        active_workspace_id: 1,
        monitor_name: "eDP-1".to_string(),
        monitor_width: 1920,
        monitor_height: 1080,
        ..Default::default()
    };

    if let Ok(raw) = send_socket_command("j/monitors")
        && let Ok(monitors) = serde_json::from_str::<Vec<serde_json::Value>>(&raw)
        && let Some(mon) = monitors
            .iter()
            .find(|m| m.get("focused").and_then(|v| v.as_bool()).unwrap_or(false))
            .or_else(|| monitors.first())
    {
        snap.monitor_name = mon
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("eDP-1")
            .to_string();
        snap.monitor_width = mon.get("width").and_then(|v| v.as_i64()).unwrap_or(1920) as i32;
        snap.monitor_height = mon.get("height").and_then(|v| v.as_i64()).unwrap_or(1080) as i32;
        if let Some(ws_id) = mon.pointer("/activeWorkspace/id").and_then(|v| v.as_i64()) {
            snap.active_workspace_id = ws_id as i32;
        }
    }

    if let Ok(raw) = send_socket_command("j/activeworkspace")
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        if let Some(id) = val.get("id").and_then(|v| v.as_i64()) {
            snap.active_workspace_id = id as i32;
        }
        snap.has_fullscreen = val
            .get("hasfullscreen")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
    }

    if let Ok(raw) = send_socket_command("j/activewindow")
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        snap.active_window_title = val
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        snap.active_window_class = val
            .get("class")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        snap.active_window_address = val
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
    }

    let mut windows_by_ws: std::collections::BTreeMap<i32, Vec<HyprWindow>> =
        std::collections::BTreeMap::new();
    if let Ok(raw) = send_socket_command("j/clients")
        && let Ok(clients) = serde_json::from_str::<Vec<serde_json::Value>>(&raw)
    {
        for c in clients {
            let mapped = c.get("mapped").and_then(|v| v.as_bool()).unwrap_or(true);
            if !mapped {
                continue;
            }
            let ws_id = c
                .pointer("/workspace/id")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let ws_name = c
                .pointer("/workspace/name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let win = HyprWindow {
                address: c
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                class: c
                    .get("class")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                initial_class: c
                    .get("initialClass")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                title: c
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                workspace_id: ws_id,
                workspace_name: ws_name,
                floating: c.get("floating").and_then(|v| v.as_bool()).unwrap_or(false),
                fullscreen: c
                    .get("fullscreen")
                    .and_then(|v| v.as_i64())
                    .map(|n| n > 0)
                    .unwrap_or(false),
                pid: c.get("pid").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            };
            snap.all_windows.push(win.clone());
            if ws_id > 0 {
                windows_by_ws.entry(ws_id).or_default().push(win);
            }
        }
    }

    let mut ws_ids: std::collections::BTreeSet<i32> = std::collections::BTreeSet::new();
    let mut ws_fs: std::collections::BTreeMap<i32, bool> = std::collections::BTreeMap::new();
    let mut ws_names: std::collections::BTreeMap<i32, String> = std::collections::BTreeMap::new();

    if let Ok(raw) = send_socket_command("j/workspaces")
        && let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(&raw)
    {
        for w in list {
            let id = w.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
            if id <= 0 {
                continue;
            }
            let name = w
                .get("name")
                .and_then(|v| v.as_str())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| id.to_string());
            let has_fs = w
                .get("hasfullscreen")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let win_count = windows_by_ws.get(&id).map(Vec::len).unwrap_or(0);
            ws_fs.insert(id, has_fs);
            ws_names.insert(id, name);
            if !hide_empty || win_count > 0 || id == snap.active_workspace_id {
                ws_ids.insert(id);
            }
        }
    }

    // Always include active workspace and any workspace holding windows.
    if snap.active_workspace_id > 0 {
        ws_ids.insert(snap.active_workspace_id);
    }
    for &id in windows_by_ws.keys() {
        ws_ids.insert(id);
    }
    if !hide_empty {
        for id in 1..=5 {
            ws_ids.insert(id);
        }
    }

    for id in ws_ids {
        let windows = windows_by_ws.remove(&id).unwrap_or_default();
        if hide_empty && windows.is_empty() && id != snap.active_workspace_id {
            continue;
        }
        snap.workspaces.push(HyprWorkspace {
            id,
            name: ws_names.remove(&id).unwrap_or_else(|| id.to_string()),
            active: id == snap.active_workspace_id,
            has_fullscreen: ws_fs.get(&id).copied().unwrap_or(false),
            windows,
        });
    }

    snap
}

pub async fn run_event_listener(tx: mpsc::UnboundedSender<HyprEvent>) {
    loop {
        let Some(path) = hypr_socket_path(".socket2.sock") else {
            tokio::time::sleep(Duration::from_secs(2)).await;
            continue;
        };
        let Ok(stream) = AsyncUnixStream::connect(&path).await else {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        };
        let mut lines = BufReader::new(stream).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let Some((kind, payload)) = line.split_once(">>") else {
                continue;
            };
            let ev = match kind {
                "workspace" | "workspacev2" | "createworkspace" | "createworkspacev2"
                | "destroyworkspace" | "destroyworkspacev2" | "focusedmon" => {
                    Some(HyprEvent::WorkspaceChanged)
                }
                "openwindow" | "closewindow" | "movewindow" | "movewindowv2" | "activewindow"
                | "activewindowv2" | "windowtitle" | "windowtitlev2" => {
                    Some(HyprEvent::WindowChanged)
                }
                "fullscreen" => Some(HyprEvent::FullscreenChanged(payload.trim() == "1")),
                "configreloaded" => Some(HyprEvent::ConfigReloaded),
                _ => None,
            };
            if let Some(event) = ev
                && tx.send(event).is_err()
            {
                return;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

pub fn parse_keybinds() -> Vec<KeybindEntry> {
    let mut entries = Vec::new();
    let lua_path = config_root().join("hypr/lua.d/keybinds.lua");
    let conf_path = config_root().join("hypr/conf.d/keybinds.conf");

    if let Ok(raw) = fs::read_to_string(&lua_path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with("hl.bind(") {
                continue;
            }
            let combo = extract_between(trimmed, "hl.bind(", ",")
                .unwrap_or_default()
                .replace("mod .. \"", "SUPER")
                .replace('"', "")
                .trim()
                .to_string();
            let description = extract_between(trimmed, "description = \"", "\"")
                .unwrap_or_else(|| "Custom binding".to_string());
            let action = extract_between(trimmed, "exec_cmd(\"", "\"")
                .or_else(|| extract_between(trimmed, "hl.dsp.", "("))
                .unwrap_or_default();
            if !combo.is_empty() && !combo.contains("tostring(") {
                entries.push(KeybindEntry {
                    combo,
                    description,
                    action,
                });
            }
        }
    } else if let Ok(raw) = fs::read_to_string(&conf_path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with("bind") {
                continue;
            }
            let Some((_, rhs)) = trimmed.split_once('=') else {
                continue;
            };
            let parts: Vec<&str> = rhs.split(',').map(str::trim).collect();
            if parts.len() >= 3 {
                let mods = parts[0].replace("$mainMod", "SUPER");
                let combo = if mods.is_empty() {
                    parts[1].to_string()
                } else {
                    format!("{mods} + {}", parts[1])
                };
                let action = parts[2..].join(", ");
                entries.push(KeybindEntry {
                    combo,
                    description: action.clone(),
                    action,
                });
            }
        }
    }
    entries
}

fn extract_between(haystack: &str, start: &str, end: &str) -> Option<String> {
    let idx = haystack.find(start)? + start.len();
    let rest = &haystack[idx..];
    let end_idx = rest.find(end)?;
    Some(rest[..end_idx].to_string())
}
