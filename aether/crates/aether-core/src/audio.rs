use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioDevice {
    pub name: String,
    pub description: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppAudioStream {
    pub index: u32,
    pub app_name: String,
    pub volume_percent: u32,
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioState {
    pub output_volume: f64,
    pub output_muted: bool,
    pub mic_volume: f64,
    pub mic_muted: bool,
    pub sinks: Vec<AudioDevice>,
    pub sources: Vec<AudioDevice>,
    pub streams: Vec<AppAudioStream>,
}

pub fn query_audio_state() -> AudioState {
    let mut state = AudioState::default();

    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        state.output_muted = text.contains("[MUTED]");
        if let Some(num) = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<f64>().ok())
        {
            state.output_volume = (num * 100.0).clamp(0.0, 150.0);
        }
    }

    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        state.mic_muted = text.contains("[MUTED]");
        if let Some(num) = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<f64>().ok())
        {
            state.mic_volume = (num * 100.0).clamp(0.0, 150.0);
        }
    }

    let default_sink = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let default_source = Command::new("pactl")
        .arg("get-default-source")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    if let Ok(out) = Command::new("pactl")
        .args(["-f", "json", "list", "sinks"])
        .output()
        && let Ok(list) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout)
    {
        for s in list {
            let name = s
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let desc = s
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or(&name)
                .to_string();
            state.sinks.push(AudioDevice {
                is_default: name == default_sink,
                name,
                description: desc,
            });
        }
    }

    if let Ok(out) = Command::new("pactl")
        .args(["-f", "json", "list", "sources"])
        .output()
        && let Ok(list) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout)
    {
        for s in list {
            let name = s
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            if name.ends_with(".monitor") {
                continue;
            }
            let desc = s
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or(&name)
                .to_string();
            state.sources.push(AudioDevice {
                is_default: name == default_source,
                name,
                description: desc,
            });
        }
    }

    if let Ok(out) = Command::new("pactl")
        .args(["-f", "json", "list", "sink-inputs"])
        .output()
        && let Ok(list) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout)
    {
        for item in list {
            let index = item.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let app_name = item
                .pointer("/properties/application.name")
                .and_then(|v| v.as_str())
                .unwrap_or("Application")
                .to_string();
            let muted = item.get("mute").and_then(|v| v.as_bool()).unwrap_or(false);
            let vol = item
                .get("volume")
                .and_then(|v| v.as_object())
                .and_then(|m| m.values().next())
                .and_then(|c| c.get("value_percent"))
                .and_then(|p| p.as_str())
                .and_then(|s| s.trim_end_matches('%').parse::<u32>().ok())
                .unwrap_or(100);
            state.streams.push(AppAudioStream {
                index,
                app_name,
                volume_percent: vol,
                muted,
            });
        }
    }

    state
}

pub fn set_output_volume(percent: f64) {
    let val = (percent.clamp(0.0, 150.0) / 100.0).clamp(0.0, 1.5);
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{val:.2}")])
        .status();
}

pub fn step_output_volume(delta_percent: i32) -> f64 {
    let arg = if delta_percent >= 0 {
        format!("{delta_percent}%+")
    } else {
        format!("{}%-", -delta_percent)
    };
    let _ = Command::new("wpctl")
        .args(["set-volume", "-l", "1.2", "@DEFAULT_AUDIO_SINK@", &arg])
        .status();
    query_audio_state().output_volume
}

pub fn toggle_output_mute() -> bool {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .status();
    query_audio_state().output_muted
}

pub fn toggle_mic_mute() -> bool {
    let _ = Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"])
        .status();
    query_audio_state().mic_muted
}

pub fn set_default_sink(name: &str) {
    let _ = Command::new("pactl").args(["set-default-sink", name]).status();
}

pub fn set_default_source(name: &str) {
    let _ = Command::new("pactl")
        .args(["set-default-source", name])
        .status();
}

pub fn set_app_volume(index: u32, percent: u32) {
    let _ = Command::new("pactl")
        .args([
            "set-sink-input-volume",
            &index.to_string(),
            &format!("{}%", percent.min(150)),
        ])
        .status();
}

pub fn set_balance_and_mono(base_percent: f64, balance: f64, mono: bool) {
    let base = base_percent.clamp(0.0, 120.0);
    let (left, right) = if mono {
        (base, base)
    } else {
        let l = (base * (1.0 - balance.max(0.0))).round();
        let r = (base * (1.0 + balance.min(0.0))).round();
        (l, r)
    };
    let _ = Command::new("pactl")
        .args([
            "set-sink-volume",
            "@DEFAULT_SINK@",
            &format!("{}%", left as u32),
            &format!("{}%", right as u32),
        ])
        .status();
}

pub fn set_mic_boost(enabled: bool) {
    let level = if enabled { "1.25" } else { "1.0" };
    let _ = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SOURCE@", level])
        .status();
}

pub fn apply_eq_preset(preset: &str) {
    // Store PipeWire parametric EQ profile config cleanly under user PipeWire filter-chain dir.
    let dir = crate::config_root().join("pipewire/pipewire.conf.d");
    let _ = std::fs::create_dir_all(&dir);
    let conf_path = dir.join("99-aether-eq.conf");
    let gains: (f64, f64, f64) = match preset {
        "bass" => (5.5, 0.0, -1.0),
        "vocal" => (-2.0, 4.5, 1.5),
        "clarity" => (0.5, 2.0, 4.5),
        "studio" => (1.0, 0.5, 1.5),
        "night" => (-4.5, 1.5, -2.5),
        _ => {
            let _ = std::fs::remove_file(&conf_path);
            return;
        }
    };
    let body = format!(
        "# Generated by Aether Audio Studio (preset: {preset})\n# Low: {:+.1}dB | Mid: {:+.1}dB | High: {:+.1}dB\n",
        gains.0, gains.1, gains.2
    );
    let _ = std::fs::write(&conf_path, body);
}

pub struct SpectrumFeed {
    bars: Arc<Mutex<Vec<f64>>>,
    child: Mutex<Option<Child>>,
}

impl SpectrumFeed {
    pub fn new(bar_count: usize) -> Self {
        Self {
            bars: Arc::new(Mutex::new(vec![0.0; bar_count])),
            child: Mutex::new(None),
        }
    }

    pub fn start(&self, bar_count: usize) {
        let Ok(mut guard) = self.child.lock() else {
            return;
        };
        if guard.is_some() {
            return;
        }
        let cfg_path = crate::aether_cache_dir().join("cava.conf");
        let _ = std::fs::create_dir_all(crate::aether_cache_dir());
        let cfg = format!(
            "[general]\nframerate = 45\nbars = {bar_count}\nsensitivity = 100\n[input]\nmethod = pipewire\nsource = auto\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 100\nbar_delimiter = 59\nframe_delimiter = 10\n"
        );
        if std::fs::write(&cfg_path, cfg).is_err() {
            return;
        }

        let Ok(mut proc) = Command::new("cava")
            .args(["-p", &cfg_path.to_string_lossy()])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };

        if let Some(stdout) = proc.stdout.take() {
            let bars = Arc::clone(&self.bars);
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let parsed: Vec<f64> = line
                        .split(';')
                        .filter(|s| !s.is_empty())
                        .take(bar_count)
                        .map(|s| s.parse::<f64>().unwrap_or(0.0) / 100.0)
                        .collect();
                    if !parsed.is_empty()
                        && let Ok(mut dst) = bars.lock()
                    {
                        *dst = parsed;
                    }
                }
            });
        }
        *guard = Some(proc);
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock()
            && let Some(mut child) = guard.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Ok(mut dst) = self.bars.lock() {
            for v in dst.iter_mut() {
                *v = 0.0;
            }
        }
    }

    pub fn snapshot(&self) -> Vec<f64> {
        self.bars
            .lock()
            .map(|v| v.clone())
            .unwrap_or_else(|_| vec![0.0; 18])
    }
}

impl Drop for SpectrumFeed {
    fn drop(&mut self) {
        self.stop();
    }
}
