use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;
use zbus::zvariant::Value;
use zbus::{Connection, interface};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopNotification {
    pub id: u32,
    pub app_name: String,
    pub summary: String,
    pub body: String,
    pub urgency: u8,
    pub actions: Vec<(String, String)>,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub enum NotifEvent {
    Received(DesktopNotification),
    Closed(u32),
}

struct NotificationServer {
    next_id: Arc<AtomicU32>,
    tx: mpsc::UnboundedSender<NotifEvent>,
}

#[interface(name = "org.freedesktop.Notifications")]
impl NotificationServer {
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        _app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, Value<'_>>,
        _expire_timeout: i32,
    ) -> u32 {
        let id = if replaces_id > 0 {
            replaces_id
        } else {
            self.next_id.fetch_add(1, Ordering::Relaxed)
        };
        let urgency = hints
            .get("urgency")
            .and_then(|v| u8::try_from(v).ok())
            .unwrap_or(1);

        let mut parsed_actions = Vec::new();
        for pair in actions.chunks(2) {
            if pair.len() == 2 {
                parsed_actions.push((pair[0].clone(), pair[1].clone()));
            }
        }

        let notif = DesktopNotification {
            id,
            app_name: if app_name.is_empty() {
                "System".to_string()
            } else {
                app_name
            },
            summary,
            body,
            urgency,
            actions: parsed_actions,
            timestamp: Local::now().format("%H:%M").to_string(),
        };
        let _ = self.tx.send(NotifEvent::Received(notif));
        id
    }

    async fn close_notification(&self, id: u32) {
        let _ = self.tx.send(NotifEvent::Closed(id));
    }

    async fn get_capabilities(&self) -> Vec<String> {
        vec![
            "body".to_string(),
            "body-markup".to_string(),
            "actions".to_string(),
            "persistence".to_string(),
        ]
    }

    async fn get_server_information(&self) -> (String, String, String, String) {
        (
            "Aether".to_string(),
            "Aether".to_string(),
            "2.0.0".to_string(),
            "1.2".to_string(),
        )
    }
}

pub async fn run_notification_daemon(tx: mpsc::UnboundedSender<NotifEvent>) -> Result<Connection, String> {
    let server = NotificationServer {
        next_id: Arc::new(AtomicU32::new(1)),
        tx,
    };
    let conn = zbus::connection::Builder::session()
        .map_err(|e| format!("dbus session builder failed: {e}"))?
        .name("org.freedesktop.Notifications")
        .map_err(|e| format!("dbus claim Notifications failed: {e}"))?
        .serve_at("/org/freedesktop/Notifications", server)
        .map_err(|e| format!("dbus serve Notifications failed: {e}"))?
        .build()
        .await
        .map_err(|e| format!("dbus build failed: {e}"))?;
    Ok(conn)
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaState {
    pub player_bus: String,
    pub player_name: String,
    pub status: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: String,
    pub position_us: i64,
    pub length_us: i64,
    pub can_seek: bool,
}

pub async fn query_mpris(conn: &Connection) -> Option<MediaState> {
    let proxy = zbus::fdo::DBusProxy::new(conn).await.ok()?;
    let names = proxy.list_names().await.ok()?;
    let mut players: Vec<String> = names
        .into_iter()
        .map(|n| n.to_string())
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        .collect();
    players.sort();

    let mut fallback: Option<MediaState> = None;
    for bus in players {
        let Ok(p) = zbus::Proxy::new(
            conn,
            bus.as_str(),
            "/org/mpris/MediaPlayer2",
            "org.mpris.MediaPlayer2.Player",
        )
        .await
        else {
            continue;
        };

        let status: String = p
            .get_property("PlaybackStatus")
            .await
            .unwrap_or_else(|_| "Stopped".to_string());
        let meta: HashMap<String, zbus::zvariant::OwnedValue> =
            p.get_property("Metadata").await.unwrap_or_default();

        let title = meta
            .get("xesam:title")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_default()
            .to_string();
        let album = meta
            .get("xesam:album")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_default()
            .to_string();
        let art_url = meta
            .get("mpris:artUrl")
            .and_then(|v| <&str>::try_from(v).ok())
            .unwrap_or_default()
            .to_string();
        let artist = meta
            .get("xesam:artist")
            .and_then(|v| Vec::<String>::try_from(v.clone()).ok())
            .map(|list| list.join(", "))
            .unwrap_or_default();
        let length_us = meta
            .get("mpris:length")
            .and_then(|v| i64::try_from(v).ok().or_else(|| u64::try_from(v).ok().map(|u| u as i64)))
            .unwrap_or(0);
        let position_us: i64 = p.get_property("Position").await.unwrap_or(0);
        let can_seek: bool = p.get_property("CanSeek").await.unwrap_or(false);

        let state = MediaState {
            player_name: bus
                .trim_start_matches("org.mpris.MediaPlayer2.")
                .split('.')
                .next()
                .unwrap_or("Media")
                .to_string(),
            player_bus: bus,
            status: status.clone(),
            title,
            artist,
            album,
            art_url,
            position_us,
            length_us,
            can_seek,
        };
        if status == "Playing" {
            return Some(state);
        }
        if fallback.is_none() && !state.title.is_empty() {
            fallback = Some(state);
        }
    }
    fallback
}

pub async fn mpris_action(conn: &Connection, bus: &str, action: &str) {
    let Ok(p) = zbus::Proxy::new(
        conn,
        bus,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )
    .await
    else {
        return;
    };
    let method = match action {
        "play-pause" => "PlayPause",
        "next" => "Next",
        "previous" => "Previous",
        _ => return,
    };
    let _ = p.call_method(method, &()).await;
}

pub async fn mpris_seek(conn: &Connection, bus: &str, offset_us: i64) {
    let Ok(p) = zbus::Proxy::new(
        conn,
        bus,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
    )
    .await
    else {
        return;
    };
    let _ = p.call_method("Seek", &(offset_us,)).await;
}

#[derive(Debug, Clone, Default)]
pub struct SyncedLyrics {
    pub lines: Vec<(i64, String)>,
}

impl SyncedLyrics {
    pub fn line_at(&self, pos_ms: i64) -> Option<&str> {
        let mut current = None;
        for (ts, text) in &self.lines {
            if *ts <= pos_ms {
                current = Some(text.as_str());
            } else {
                break;
            }
        }
        current
    }
}

pub fn fetch_synced_lyrics(artist: &str, title: &str) -> Option<SyncedLyrics> {
    if title.trim().is_empty() {
        return None;
    }
    let encode = |s: &str| -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                b' ' => "+".to_string(),
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    let url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}",
        encode(artist),
        encode(title)
    );
    let val: serde_json::Value = ureq::get(&url)
        .set("User-Agent", "AetherShell/2.0")
        .call()
        .ok()?
        .into_json()
        .ok()?;
    let synced = val.get("syncedLyrics").and_then(|v| v.as_str())?;
    let mut lines = Vec::new();
    for raw in synced.lines() {
        if let Some(rest) = raw.strip_prefix('[')
            && let Some((ts_str, text)) = rest.split_once(']')
            && let Some((min_s, sec_s)) = ts_str.split_once(':')
            && let (Ok(min), Ok(sec)) = (min_s.parse::<f64>(), sec_s.parse::<f64>())
        {
            let ms = ((min * 60.0 + sec) * 1000.0) as i64;
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                lines.push((ms, trimmed.to_string()));
            }
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(SyncedLyrics { lines })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryState {
    pub present: bool,
    pub percent: f64,
    pub charging: bool,
    pub power_watts: f64,
    pub health_percent: f64,
    pub cycle_count: u32,
    pub charge_threshold: Option<u8>,
    pub on_battery: bool,
}

pub fn read_battery_state() -> BatteryState {
    let base = Path::new("/sys/class/power_supply/BAT0");
    if !base.exists() {
        return BatteryState::default();
    }
    let read_f64 = |name: &str| -> f64 {
        fs::read_to_string(base.join(name))
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    let status = fs::read_to_string(base.join("status"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let capacity = read_f64("capacity").clamp(0.0, 100.0);
    let power_uw = read_f64("power_now");
    let energy_full = read_f64("energy_full");
    let energy_design = read_f64("energy_full_design");
    let health = if energy_design > 0.0 {
        (energy_full / energy_design * 100.0).clamp(0.0, 100.0)
    } else {
        100.0
    };
    let cycle_count = fs::read_to_string(base.join("cycle_count"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let threshold = fs::read_to_string(base.join("charge_control_end_threshold"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok());

    BatteryState {
        present: true,
        percent: capacity,
        charging: status == "Charging" || status == "Full",
        power_watts: power_uw / 1_000_000.0,
        health_percent: health,
        cycle_count,
        charge_threshold: threshold,
        on_battery: status == "Discharging",
    }
}

pub fn set_thinkpad_charge_threshold(percent: u8) -> Result<(), String> {
    let clamped = percent.clamp(50, 100);
    let path = "/sys/class/power_supply/BAT0/charge_control_end_threshold";
    if fs::write(path, format!("{clamped}\n")).is_ok() {
        return Ok(());
    }
    let status = Command::new("pkexec")
        .args([
            "sh",
            "-c",
            &format!("echo {clamped} > {path}"),
        ])
        .status()
        .map_err(|e| format!("failed to invoke pkexec: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("threshold update cancelled or denied".to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub secured: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkState {
    pub wifi_enabled: bool,
    pub connected_ssid: String,
    pub signal: u8,
    pub networks: Vec<WifiNetwork>,
}

pub fn query_network_state() -> NetworkState {
    let wifi_enabled = Command::new("nmcli")
        .args(["radio", "wifi"])
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "enabled")
        .unwrap_or(false);
    let mut state = NetworkState {
        wifi_enabled,
        ..Default::default()
    };
    if !wifi_enabled {
        return state;
    }

    if let Ok(out) = Command::new("nmcli")
        .args([
            "-t",
            "-f",
            "ACTIVE,SSID,SIGNAL,SECURITY",
            "dev",
            "wifi",
            "list",
            "--rescan",
            "no",
        ])
        .stdin(Stdio::null())
        .output()
    {
        let mut seen = std::collections::HashSet::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() < 4 {
                continue;
            }
            let ssid = parts[1].trim().to_string();
            if ssid.is_empty() || !seen.insert(ssid.clone()) {
                continue;
            }
            let active = parts[0] == "yes";
            let signal = parts[2].parse::<u8>().unwrap_or(0);
            let secured = !parts[3].trim().is_empty() && parts[3] != "--";
            if active {
                state.connected_ssid = ssid.clone();
                state.signal = signal;
            }
            state.networks.push(WifiNetwork {
                ssid,
                signal,
                secured,
                active,
            });
        }
        state.networks.sort_by(|a, b| b.active.cmp(&a.active).then(b.signal.cmp(&a.signal)));
    }
    state
}

pub fn set_wifi_enabled(enabled: bool) {
    let _ = Command::new("nmcli")
        .args(["radio", "wifi", if enabled { "on" } else { "off" }])
        .status();
}

pub fn connect_wifi(ssid: &str) {
    let _ = Command::new("nmcli")
        .args(["dev", "wifi", "connect", ssid])
        .spawn();
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BluetoothDevice {
    pub mac: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BluetoothState {
    pub powered: bool,
    pub devices: Vec<BluetoothDevice>,
}

pub fn query_bluetooth_state() -> BluetoothState {
    let powered = Command::new("bluetoothctl")
        .arg("show")
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("Powered: yes"))
        .unwrap_or(false);
    let mut state = BluetoothState {
        powered,
        devices: Vec::new(),
    };
    if !powered {
        return state;
    }

    let connected_set: std::collections::HashSet<String> = Command::new("bluetoothctl")
        .args(["devices", "Connected"])
        .stdin(Stdio::null())
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.split_whitespace().nth(1).map(ToOwned::to_owned))
                .collect()
        })
        .unwrap_or_default();

    if let Ok(out) = Command::new("bluetoothctl")
        .arg("devices")
        .stdin(Stdio::null())
        .output()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut parts = line.splitn(3, ' ');
            let _prefix = parts.next();
            if let (Some(mac), Some(name)) = (parts.next(), parts.next()) {
                state.devices.push(BluetoothDevice {
                    mac: mac.to_string(),
                    name: name.to_string(),
                    connected: connected_set.contains(mac),
                });
            }
        }
    }
    state
}

pub fn set_bluetooth_powered(enabled: bool) {
    let _ = Command::new("bluetoothctl")
        .args(["power", if enabled { "on" } else { "off" }])
        .status();
}

pub fn toggle_bluetooth_device(mac: &str, currently_connected: bool) {
    let _ = Command::new("bluetoothctl")
        .args([if currently_connected { "disconnect" } else { "connect" }, mac])
        .spawn();
}
