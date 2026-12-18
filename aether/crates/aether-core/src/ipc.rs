use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use crate::ipc_socket_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
pub enum IpcRequest {
    Ping,
    Status,
    Reload,
    TogglePanel { panel: String },
    OpenPanel { panel: String },
    CloseAll,
    OpenSettings { page: Option<String> },
    SetThemeStyle { style: String },
    SetPalette { name: String },
    SetColorMode { mode: String },
    SetWallpaper { path: String },
    SyncWallpaper,
    SetShader { name: String },
    Zoom { action: String },
    Volume { action: String },
    Brightness { action: String },
    ToggleGameMode,
    ToggleFocusMode,
    Lock,
    Screenshot { mode: String, edit: bool },
    RecordToggle { audio: bool },
    Ocr,
    ColorPicker,
    Scratchpad { name: String },
    Pomodoro { action: String },
    NotifyOsd { icon: String, label: String, value: Option<f64> },
    Rollback { snapshot: Option<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcResponse {
    pub ok: bool,
    pub message: String,
    #[serde(default)]
    pub data: serde_json::Value,
}

impl IpcResponse {
    pub fn ok(msg: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: msg.into(),
            data: serde_json::Value::Null,
        }
    }

    pub fn with_data(msg: impl Into<String>, data: serde_json::Value) -> Self {
        Self {
            ok: true,
            message: msg.into(),
            data,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: msg.into(),
            data: serde_json::Value::Null,
        }
    }
}

pub fn send_ipc(req: &IpcRequest) -> Result<IpcResponse, String> {
    let sock = ipc_socket_path();
    let mut stream = UnixStream::connect(&sock)
        .map_err(|e| format!("aether-shell is not reachable at {}: {e}", sock.display()))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let mut payload = serde_json::to_string(req).map_err(|e| e.to_string())?;
    payload.push('\n');
    stream
        .write_all(payload.as_bytes())
        .map_err(|e| format!("failed to send IPC request: {e}"))?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("failed to read IPC response: {e}"))?;
    serde_json::from_str(line.trim()).map_err(|e| format!("invalid IPC reply: {e}"))
}
