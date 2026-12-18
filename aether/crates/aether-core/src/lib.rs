pub mod audio;
pub mod color;
pub mod config;
pub mod dbus;
pub mod hyprland;
pub mod ipc;
pub mod system;
pub mod wallpaper;

use std::env;
use std::path::PathBuf;

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn config_root() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn data_root() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

pub fn cache_root() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".cache"))
}

pub fn runtime_dir() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn aether_config_dir() -> PathBuf {
    config_root().join("aether")
}

pub fn aether_config_path() -> PathBuf {
    aether_config_dir().join("config.toml")
}

pub fn aether_state_dir() -> PathBuf {
    data_root().join("aether")
}

pub fn aether_snapshots_dir() -> PathBuf {
    aether_state_dir().join("snapshots")
}

pub fn aether_cache_dir() -> PathBuf {
    cache_root().join("aether")
}

pub fn dotfiles_repo_dir() -> PathBuf {
    if let Some(p) = env::var_os("AETHER_DOTS_DIR") {
        return PathBuf::from(p);
    }
    home_dir().join("aether-dots")
}

pub fn ipc_socket_path() -> PathBuf {
    runtime_dir().join("aether").join("ipc.sock")
}

/// Runs blocking I/O or subprocess work off the GTK main thread and cleanly reaps child processes.
pub fn spawn_bg(task: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("aether-bg".to_string())
        .spawn(task);
}
