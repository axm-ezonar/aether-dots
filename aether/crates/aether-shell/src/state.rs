use aether_core::audio::{AudioState, SpectrumFeed};
use aether_core::color::{ResolvedPalette, resolve_palette, sync_system_themes};
use aether_core::config::AetherConfig;
use aether_core::dbus::{
    BatteryState, BluetoothState, DesktopNotification, MediaState, NetworkState, SyncedLyrics,
};
use aether_core::hyprland::{HyprSnapshot, SavedVisualState};
use aether_core::spawn_bg;
use aether_core::system::{CpuTimes, TelemetrySnapshot, WeatherData};
use aether_core::wallpaper::query_live_wallpaper;
use aether_ui::glass::build_shell_css;
use gtk4::CssProvider;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropdownKind {
    None,
    Dashboard,
    ControlCenter,
    Calendar,
    Notifications,
    AudioMixer,
    Clipboard,
    ProcessMonitor,
    IslandDeck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandMode {
    Idle,
    Expanded,
}

pub type SharedState = Rc<RefCell<AppState>>;
pub type SettingsOpener = Rc<RefCell<Option<Box<dyn Fn(Option<String>)>>>>;
pub type ActionSlot = Rc<RefCell<Option<Box<dyn Fn()>>>>;

pub struct AppState {
    pub config: AetherConfig,
    pub palette: ResolvedPalette,
    pub active_wallpaper: Option<PathBuf>,
    pub hypr: HyprSnapshot,
    pub media: Option<MediaState>,
    pub lyrics_track_key: String,
    pub lyrics: Option<SyncedLyrics>,
    pub battery: BatteryState,
    pub cpu_times: CpuTimes,
    pub telemetry: TelemetrySnapshot,
    pub cpu_history: VecDeque<f64>,
    pub ram_history: VecDeque<f64>,
    pub temp_history: VecDeque<f64>,
    pub audio: AudioState,
    pub network: NetworkState,
    pub bluetooth: BluetoothState,
    pub notifications: Vec<DesktopNotification>,
    pub weather: Option<WeatherData>,
    pub active_dropdown: DropdownKind,
    pub island_mode: IslandMode,
    pub zoom_factor: f64,
    pub game_mode: bool,
    pub focus_mode: bool,
    pub saved_visual: Option<SavedVisualState>,
    pub recording: bool,
    pub pomodoro_running: bool,
    pub pomodoro_remaining_sec: u32,
    pub spectrum: Arc<SpectrumFeed>,
    pub css_provider: CssProvider,
    pub theme_revision: u64,
    pub refresh_callbacks: Vec<Box<dyn Fn()>>,
}

impl AppState {
    pub fn new(css_provider: CssProvider) -> Self {
        let mut config = AetherConfig::load();
        let active_wallpaper = query_live_wallpaper(&config);
        if let Some(ref wp) = active_wallpaper {
            let s = wp.to_string_lossy().into_owned();
            if config.wallpaper.current != s {
                config.wallpaper.current = s;
                let _ = config.save();
            }
        }
        let palette = resolve_palette(&config, active_wallpaper.as_deref());
        let css = build_shell_css(&config, &palette);
        css_provider.load_from_string(&css);

        let hypr = aether_core::hyprland::query_snapshot(config.workspaces.hide_empty);
        let battery = aether_core::dbus::read_battery_state();
        let mut cpu_times = aether_core::system::read_cpu_times();
        let telemetry = aether_core::system::read_telemetry(&mut cpu_times);
        let zoom_factor = aether_core::hyprland::get_cursor_zoom();

        let mut cpu_history = VecDeque::with_capacity(32);
        let mut ram_history = VecDeque::with_capacity(32);
        let mut temp_history = VecDeque::with_capacity(32);
        for _ in 0..24 {
            cpu_history.push_back(telemetry.cpu_percent);
            ram_history.push_back(telemetry.ram_percent);
            temp_history.push_back(telemetry.temp_c);
        }

        // Seed network state as enabled until first async probe returns so icon never flashes error red.
        let network = NetworkState {
            wifi_enabled: true,
            signal: 75,
            ..Default::default()
        };

        Self {
            config,
            palette,
            active_wallpaper,
            hypr,
            media: None,
            lyrics_track_key: String::new(),
            lyrics: None,
            battery,
            cpu_times,
            telemetry,
            cpu_history,
            ram_history,
            temp_history,
            audio: AudioState {
                output_volume: 100.0,
                ..Default::default()
            },
            network,
            bluetooth: BluetoothState::default(),
            notifications: Vec::new(),
            weather: None,
            active_dropdown: DropdownKind::None,
            island_mode: IslandMode::Idle,
            zoom_factor,
            game_mode: false,
            focus_mode: false,
            saved_visual: None,
            recording: false,
            pomodoro_running: false,
            pomodoro_remaining_sec: 25 * 60,
            spectrum: Arc::new(SpectrumFeed::new(18)),
            css_provider,
            theme_revision: 1,
            refresh_callbacks: Vec::new(),
        }
    }

    pub fn push_telemetry_sample(&mut self, snap: TelemetrySnapshot) {
        self.telemetry = snap;
        if self.cpu_history.len() >= 32 {
            self.cpu_history.pop_front();
        }
        if self.ram_history.len() >= 32 {
            self.ram_history.pop_front();
        }
        if self.temp_history.len() >= 32 {
            self.temp_history.pop_front();
        }
        self.cpu_history.push_back(self.telemetry.cpu_percent);
        self.ram_history.push_back(self.telemetry.ram_percent);
        self.temp_history.push_back(self.telemetry.temp_c);
    }

    pub fn recompute_palette_and_css(&mut self, sync_os: bool) {
        let wp = self.active_wallpaper.clone();
        self.palette = resolve_palette(&self.config, wp.as_deref());
        let css = build_shell_css(&self.config, &self.palette);
        self.css_provider.load_from_string(&css);
        self.theme_revision = self.theme_revision.wrapping_add(1);

        if sync_os {
            let cfg_clone = self.config.clone();
            let pal_clone = self.palette.clone();
            spawn_bg(move || {
                sync_system_themes(&cfg_clone, &pal_clone);
            });
        }
    }

    pub fn save_and_apply(&mut self, sync_hypr: bool, sync_os: bool) {
        let _ = self.config.save();
        self.recompute_palette_and_css(sync_os);
        if sync_hypr {
            let cfg_clone = self.config.clone();
            spawn_bg(move || {
                aether_core::hyprland::apply_runtime_settings(&cfg_clone);
            });
        }
    }

    /// Only runs PipeWire/cava capture while an explicit visualizer drawer is open and unobstructed.
    pub fn should_run_spectrum(&self) -> bool {
        if self.game_mode && self.config.power.game_mode_pause_visualizers {
            return false;
        }
        if self.hypr.has_fullscreen || self.config.island.spectrum_style == "off" {
            return false;
        }
        matches!(
            self.active_dropdown,
            DropdownKind::Dashboard | DropdownKind::IslandDeck
        )
    }

    pub fn sync_spectrum_lifecycle(&self) {
        if self.should_run_spectrum() {
            self.spectrum.start(18);
        } else {
            self.spectrum.stop();
        }
    }
}

pub fn notify_ui_refresh(state: &SharedState) {
    let callbacks_len = state.borrow().refresh_callbacks.len();
    for i in 0..callbacks_len {
        let cb_ptr = {
            let st = state.borrow();
            std::ptr::from_ref(st.refresh_callbacks[i].as_ref())
        };
        unsafe { (*cb_ptr)() };
    }
}
