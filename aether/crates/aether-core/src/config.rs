use chrono::Local;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::{aether_config_dir, aether_config_path, aether_snapshots_dir, home_dir};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AetherConfig {
    pub theme: ThemeConfig,
    pub glass: GlassConfig,
    pub palette: PaletteConfig,
    pub wallpaper: WallpaperConfig,
    pub cursor: CursorConfig,
    pub icons: IconConfig,
    pub typography: TypographyConfig,
    pub bar: BarConfig,
    pub island: IslandConfig,
    pub workspaces: WorkspaceConfig,
    pub dock: DockConfig,
    pub dashboard: DashboardConfig,
    pub control_center: ControlCenterConfig,
    pub launcher: LauncherConfig,
    pub notifications: NotificationConfig,
    pub lockscreen: LockscreenConfig,
    pub widgets: WidgetsConfig,
    pub animations: AnimationConfig,
    pub hyprland: HyprlandConfig,
    pub shaders: ShaderConfig,
    pub display_zoom: DisplayZoomConfig,
    pub input: InputConfig,
    pub audio: AudioConfig,
    pub terminal: TerminalConfig,
    pub power: PowerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ThemeConfig {
    pub style: String,
    pub mode: String,
    pub corner_radius: i32,
    pub density: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            style: "liquid-glass".to_string(),
            mode: "dark".to_string(),
            corner_radius: 16,
            density: "comfortable".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GlassConfig {
    pub translucency: f64,
    pub blur_enabled: bool,
    pub blur_size: i32,
    pub blur_passes: i32,
    pub blur_noise: f64,
    pub blur_vibrancy: f64,
    pub specular_rim: f64,
    pub refraction_thickness: f64,
    pub pointer_sheen: bool,
    pub adaptive_luminance_tint: bool,
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self {
            translucency: 0.76,
            blur_enabled: true,
            blur_size: 5,
            blur_passes: 2,
            blur_noise: 0.015,
            blur_vibrancy: 0.22,
            specular_rim: 0.28,
            refraction_thickness: 1.5,
            pointer_sheen: true,
            adaptive_luminance_tint: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PaletteConfig {
    pub source: String,
    pub preset: String,
    pub matugen_scheme: String,
    pub custom_primary: String,
    pub custom_secondary: String,
    pub custom_surface: String,
    pub custom_accent: String,
    pub sync_system_apps: bool,
}

impl Default for PaletteConfig {
    fn default() -> Self {
        Self {
            source: "wallpaper".to_string(),
            preset: "crimson-obsidian".to_string(),
            matugen_scheme: "vibrant".to_string(),
            custom_primary: "#d95b66".to_string(),
            custom_secondary: "#e28b79".to_string(),
            custom_surface: "#121014".to_string(),
            custom_accent: "#f0a070".to_string(),
            sync_system_apps: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WallpaperConfig {
    pub directory: String,
    pub current: String,
    pub transition: String,
    pub transition_fps: i32,
    pub transition_duration: f64,
    pub video_pause_on_battery: bool,
    pub video_pause_on_fullscreen: bool,
    pub auto_extract_palette: bool,
    pub favorites: Vec<String>,
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            directory: home_dir()
                .join("Pictures/Wallpapers")
                .to_string_lossy()
                .into_owned(),
            current: String::new(),
            transition: "grow".to_string(),
            transition_fps: 60,
            transition_duration: 0.7,
            video_pause_on_battery: true,
            video_pause_on_fullscreen: true,
            auto_extract_palette: true,
            favorites: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CursorConfig {
    pub theme: String,
    pub size: i32,
    pub inactive_timeout: f64,
    pub zoom_speed: f64,
    pub sync_gtk_qt: bool,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            theme: "Bibata-Modern-Classic".to_string(),
            size: 24,
            inactive_timeout: 5.0,
            zoom_speed: 1.0,
            sync_gtk_qt: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct IconConfig {
    pub system_theme: String,
    pub battery_style: String,
    pub indicator_style: String,
    pub stroke_weight: f64,
    pub show_battery_percent: bool,
}

impl Default for IconConfig {
    fn default() -> Self {
        Self {
            system_theme: "Papirus-Dark".to_string(),
            battery_style: "filled".to_string(),
            indicator_style: "rounded".to_string(),
            stroke_weight: 1.75,
            show_battery_percent: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TypographyConfig {
    pub ui_font: String,
    pub mono_font: String,
    pub display_font: String,
    pub font_weight: i32,
    pub tabular_numerals: bool,
    pub ui_scale: f64,
}

impl Default for TypographyConfig {
    fn default() -> Self {
        Self {
            ui_font: "Inter".to_string(),
            mono_font: "JetBrainsMono Nerd Font".to_string(),
            display_font: "Inter".to_string(),
            font_weight: 500,
            tabular_numerals: true,
            ui_scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct BarConfig {
    pub position: String,
    pub style: String,
    pub height: i32,
    pub margin_top: i32,
    pub margin_horizontal: i32,
    pub padding: i32,
    pub left_modules: Vec<String>,
    pub center_modules: Vec<String>,
    pub right_modules: Vec<String>,
    pub hidden_modules: Vec<String>,
    pub module_accents: std::collections::BTreeMap<String, String>,
    pub pill_style: String,
}

impl Default for BarConfig {
    fn default() -> Self {
        Self {
            position: "top".to_string(),
            style: "floating".to_string(),
            height: 40,
            margin_top: 8,
            margin_horizontal: 12,
            padding: 8,
            left_modules: vec![
                "launcher".to_string(),
                "workspaces".to_string(),
                "active-window".to_string(),
            ],
            center_modules: vec!["island".to_string()],
            right_modules: vec![
                "zoom-hud".to_string(),
                "telemetry".to_string(),
                "audio".to_string(),
                "network".to_string(),
                "battery".to_string(),
                "notifications".to_string(),
                "clock".to_string(),
                "control-trigger".to_string(),
            ],
            hidden_modules: Vec::new(),
            module_accents: std::collections::BTreeMap::new(),
            pill_style: "glass".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct IslandConfig {
    pub idle_width: i32,
    pub idle_height: i32,
    pub hover_peek: bool,
    pub click_expand: bool,
    pub spring_stiffness: f64,
    pub spring_damping: f64,
    pub corner_radius: i32,
    pub spectrum_style: String,
    pub show_lyrics: bool,
    pub show_pomodoro: bool,
    pub show_recording: bool,
}

impl Default for IslandConfig {
    fn default() -> Self {
        Self {
            idle_width: 240,
            idle_height: 30,
            hover_peek: true,
            click_expand: true,
            spring_stiffness: 290.0,
            spring_damping: 34.0,
            corner_radius: 15,
            spectrum_style: "bars".to_string(),
            show_lyrics: true,
            show_pomodoro: true,
            show_recording: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WorkspaceConfig {
    pub hide_empty: bool,
    pub infinite_scroll: bool,
    pub scroll_debounce_ms: u64,
    pub invert_scroll: bool,
    pub pill_geometry: String,
    pub hover_window_peek: bool,
    pub active_animation: String,
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            hide_empty: true,
            infinite_scroll: true,
            scroll_debounce_ms: 85,
            invert_scroll: false,
            pill_geometry: "number-icons".to_string(),
            hover_window_peek: true,
            active_animation: "spring-slide".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DockConfig {
    pub enabled: bool,
    pub position: String,
    pub visibility: String,
    pub icon_size: i32,
    pub hover_magnification: f64,
    pub spacing: i32,
    pub glass_backdrop: bool,
    pub pinned_apps: Vec<String>,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: "bottom".to_string(),
            visibility: "smart-dodge".to_string(),
            icon_size: 40,
            hover_magnification: 1.32,
            spacing: 8,
            glass_backdrop: true,
            pinned_apps: vec![
                "kitty".to_string(),
                "firefox".to_string(),
                "thunar".to_string(),
                "code".to_string(),
                "spotify".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DashboardConfig {
    pub show_media: bool,
    pub show_telemetry: bool,
    pub show_weather: bool,
    pub show_calendar: bool,
    pub show_todo: bool,
    pub weather_location: String,
    pub weather_lat: f64,
    pub weather_lon: f64,
    pub weather_units: String,
    pub todos: Vec<TodoItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TodoItem {
    pub text: String,
    pub done: bool,
}

impl Default for DashboardConfig {
    fn default() -> Self {
        Self {
            show_media: true,
            show_telemetry: true,
            show_weather: true,
            show_calendar: true,
            show_todo: true,
            weather_location: "Cairo".to_string(),
            weather_lat: 30.0444,
            weather_lon: 31.2357,
            weather_units: "celsius".to_string(),
            todos: vec![
                TodoItem {
                    text: "Review Hyprland workspace profiles".to_string(),
                    done: false,
                },
                TodoItem {
                    text: "Sync dotfiles snapshot".to_string(),
                    done: false,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ControlCenterConfig {
    pub show_wifi: bool,
    pub show_bluetooth: bool,
    pub show_brightness: bool,
    pub show_night_light: bool,
    pub show_caffeine: bool,
    pub show_dnd: bool,
    pub show_shader_quick: bool,
    pub show_power_profile: bool,
    pub night_light_temp: i32,
    pub night_light_enabled: bool,
    pub caffeine_enabled: bool,
    pub dnd_enabled: bool,
    pub custom_actions: Vec<QuickAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuickAction {
    pub label: String,
    pub command: String,
}

impl Default for ControlCenterConfig {
    fn default() -> Self {
        Self {
            show_wifi: true,
            show_bluetooth: true,
            show_brightness: true,
            show_night_light: true,
            show_caffeine: true,
            show_dnd: true,
            show_shader_quick: true,
            show_power_profile: true,
            night_light_temp: 4200,
            night_light_enabled: false,
            caffeine_enabled: false,
            dnd_enabled: false,
            custom_actions: vec![
                QuickAction {
                    label: "Color Picker".to_string(),
                    command: "aether colorpicker".to_string(),
                },
                QuickAction {
                    label: "Screen OCR".to_string(),
                    command: "aether ocr".to_string(),
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LauncherConfig {
    pub width: i32,
    pub max_results: usize,
    pub frequency_ranking: bool,
    pub glass_depth: f64,
    pub enable_calc: bool,
    pub enable_shell: bool,
    pub enable_windows: bool,
    pub enable_files: bool,
    pub enable_clipboard: bool,
    pub enable_symbols: bool,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            width: 620,
            max_results: 8,
            frequency_ranking: true,
            glass_depth: 0.84,
            enable_calc: true,
            enable_shell: true,
            enable_windows: true,
            enable_files: true,
            enable_clipboard: true,
            enable_symbols: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NotificationConfig {
    pub corner: String,
    pub toast_width: i32,
    pub max_visible: usize,
    pub timeout_low_ms: u64,
    pub timeout_normal_ms: u64,
    pub timeout_critical_ms: u64,
    pub group_by_app: bool,
    pub muted_apps: Vec<String>,
    pub osd_enabled: bool,
    pub osd_duration_ms: u64,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            corner: "top-right".to_string(),
            toast_width: 344,
            max_visible: 4,
            timeout_low_ms: 3500,
            timeout_normal_ms: 5500,
            timeout_critical_ms: 0,
            group_by_app: true,
            muted_apps: Vec::new(),
            osd_enabled: true,
            osd_duration_ms: 1700,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LockscreenConfig {
    pub clock_position: String,
    pub clock_size: i32,
    pub format_24h: bool,
    pub show_media: bool,
    pub show_weather: bool,
    pub show_greeting: bool,
    pub greeting_text: String,
    pub blur_strength: f64,
    pub dim_amount: f64,
    pub fingerprint_ring: bool,
    pub idle_dim_ac_sec: u32,
    pub idle_lock_ac_sec: u32,
    pub idle_dpms_ac_sec: u32,
    pub idle_dim_bat_sec: u32,
    pub idle_lock_bat_sec: u32,
    pub idle_dpms_bat_sec: u32,
}

impl Default for LockscreenConfig {
    fn default() -> Self {
        Self {
            clock_position: "top-center".to_string(),
            clock_size: 84,
            format_24h: true,
            show_media: true,
            show_weather: true,
            show_greeting: true,
            greeting_text: "Welcome back".to_string(),
            blur_strength: 18.0,
            dim_amount: 0.36,
            fingerprint_ring: true,
            idle_dim_ac_sec: 300,
            idle_lock_ac_sec: 600,
            idle_dpms_ac_sec: 900,
            idle_dim_bat_sec: 120,
            idle_lock_bat_sec: 240,
            idle_dpms_bat_sec: 360,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WidgetsConfig {
    pub locked: bool,
    pub grid_snap: i32,
    pub opacity: f64,
    pub show_clock: bool,
    pub show_weather: bool,
    pub show_vinyl: bool,
    pub show_telemetry: bool,
    pub show_notes: bool,
    pub note_text: String,
    pub clock_pos: [i32; 2],
    pub weather_pos: [i32; 2],
    pub vinyl_pos: [i32; 2],
    pub telemetry_pos: [i32; 2],
    pub notes_pos: [i32; 2],
}

impl Default for WidgetsConfig {
    fn default() -> Self {
        Self {
            locked: false,
            grid_snap: 16,
            opacity: 0.88,
            show_clock: false,
            show_weather: false,
            show_vinyl: false,
            show_telemetry: false,
            show_notes: false,
            note_text: "Scratch notes synced automatically.".to_string(),
            clock_pos: [64, 96],
            weather_pos: [64, 240],
            vinyl_pos: [64, 416],
            telemetry_pos: [384, 96],
            notes_pos: [384, 288],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AnimationConfig {
    pub master_speed: f64,
    pub curve_preset: String,
    pub windows_anim: String,
    pub workspaces_anim: String,
    pub layers_anim: String,
    pub popups_anim: String,
    pub uhd620_guard: bool,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            master_speed: 1.0,
            curve_preset: "snappy".to_string(),
            windows_anim: "popin".to_string(),
            workspaces_anim: "slide".to_string(),
            layers_anim: "fade".to_string(),
            popups_anim: "spring".to_string(),
            uhd620_guard: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HyprlandConfig {
    pub layout: String,
    pub gaps_in: i32,
    pub gaps_out: i32,
    pub border_size: i32,
    pub border_gradient_angle: i32,
    pub animated_border: bool,
    pub drop_shadows: bool,
    pub smart_gaps: bool,
    pub smart_borders: bool,
    pub follow_mouse: i32,
    pub scratchpad_name: String,
}

impl Default for HyprlandConfig {
    fn default() -> Self {
        Self {
            layout: "dwindle".to_string(),
            gaps_in: 6,
            gaps_out: 12,
            border_size: 2,
            border_gradient_angle: 45,
            animated_border: false,
            drop_shadows: true,
            smart_gaps: false,
            smart_borders: false,
            follow_mouse: 1,
            scratchpad_name: "scratchpad".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ShaderConfig {
    pub active: String,
    pub intensity: f64,
}

impl Default for ShaderConfig {
    fn default() -> Self {
        Self {
            active: "normal".to_string(),
            intensity: 0.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DisplayZoomConfig {
    pub max_zoom: f64,
    pub step_sensitivity: f64,
    pub smooth_easing: bool,
    pub show_hud_pill: bool,
    pub monitor_name: String,
    pub monitor_mode: String,
    pub monitor_scale: f64,
    pub sunset_auto_schedule: bool,
    pub sunset_day_temp: i32,
    pub sunset_night_temp: i32,
    pub sunset_start_hour: u32,
    pub sunset_end_hour: u32,
}

impl Default for DisplayZoomConfig {
    fn default() -> Self {
        Self {
            max_zoom: 4.0,
            step_sensitivity: 0.25,
            smooth_easing: true,
            show_hud_pill: true,
            monitor_name: "eDP-1".to_string(),
            monitor_mode: "1920x1080@60".to_string(),
            monitor_scale: 1.0,
            sunset_auto_schedule: false,
            sunset_day_temp: 6500,
            sunset_night_temp: 4000,
            sunset_start_hour: 19,
            sunset_end_hour: 6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct InputConfig {
    pub touchpad_sensitivity: f64,
    pub natural_scroll: bool,
    pub tap_to_click: bool,
    pub three_finger_swipe: bool,
    pub edge_swipe_dashboard: bool,
    pub edge_swipe_control: bool,
    pub kb_repeat_rate: i32,
    pub kb_repeat_delay: i32,
    pub capslock_remap: String,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            touchpad_sensitivity: 0.15,
            natural_scroll: true,
            tap_to_click: true,
            three_finger_swipe: true,
            edge_swipe_dashboard: true,
            edge_swipe_control: true,
            kb_repeat_rate: 35,
            kb_repeat_delay: 260,
            capslock_remap: "none".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AudioConfig {
    pub balance: f64,
    pub mono: bool,
    pub eq_preset: String,
    pub mic_boost: bool,
    pub noise_suppression: bool,
    pub visualizer_sensitivity: f64,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            balance: 0.0,
            mono: false,
            eq_preset: "flat".to_string(),
            mic_boost: false,
            noise_suppression: false,
            visualizer_sensitivity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TerminalConfig {
    pub font_family: String,
    pub font_size: f64,
    pub background_opacity: f64,
    pub background_blur: bool,
    pub window_padding: i32,
    pub cursor_shape: String,
    pub cursor_blink: bool,
    pub cursor_trail: bool,
    pub starship_preset: String,
    pub fastfetch_art: String,
    pub fastfetch_show_colors: bool,
    pub fastfetch_show_battery: bool,
    pub sync_palette: bool,
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            font_family: "JetBrainsMono Nerd Font".to_string(),
            font_size: 11.0,
            background_opacity: 0.88,
            background_blur: true,
            window_padding: 12,
            cursor_shape: "beam".to_string(),
            cursor_blink: true,
            cursor_trail: true,
            starship_preset: "minimal".to_string(),
            fastfetch_art: "arch_small".to_string(),
            fastfetch_show_colors: true,
            fastfetch_show_battery: true,
            sync_palette: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PowerConfig {
    pub power_profile: String,
    pub game_mode_disable_blur: bool,
    pub game_mode_disable_animations: bool,
    pub game_mode_disable_gaps: bool,
    pub game_mode_pause_visualizers: bool,
    pub focus_mode_hide_dock: bool,
    pub focus_mode_grayscale: bool,
    pub focus_mode_link_pomodoro: bool,
    pub battery_conservation_threshold: u8,
}

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            power_profile: "balanced".to_string(),
            game_mode_disable_blur: true,
            game_mode_disable_animations: true,
            game_mode_disable_gaps: true,
            game_mode_pause_visualizers: true,
            focus_mode_hide_dock: true,
            focus_mode_grayscale: false,
            focus_mode_link_pomodoro: true,
            battery_conservation_threshold: 80,
        }
    }
}

impl AetherConfig {
    pub fn load() -> Self {
        let path = aether_config_path();
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(cfg) = toml::from_str::<Self>(&raw)
        {
            return cfg;
        }
        let cfg = Self::default();
        let _ = cfg.save();
        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = aether_config_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("create config dir failed: {e}"))?;
        let path = aether_config_path();
        let tmp = dir.join(".config.toml.tmp");
        let serialized =
            toml::to_string_pretty(self).map_err(|e| format!("serialize config failed: {e}"))?;
        fs::write(&tmp, serialized).map_err(|e| format!("write temp config failed: {e}"))?;
        fs::rename(&tmp, &path).map_err(|e| format!("atomic rename failed: {e}"))?;
        Ok(())
    }

    pub fn export_snapshot(&self, label: Option<&str>) -> Result<PathBuf, String> {
        let dir = aether_snapshots_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("create snapshots dir failed: {e}"))?;
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        let slug = label
            .map(|s| {
                s.chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect::<String>()
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "snapshot".to_string());
        let file = dir.join(format!("{stamp}-{slug}.toml"));
        let serialized =
            toml::to_string_pretty(self).map_err(|e| format!("serialize snapshot failed: {e}"))?;
        fs::write(&file, serialized).map_err(|e| format!("write snapshot failed: {e}"))?;
        Ok(file)
    }

    pub fn list_snapshots() -> Vec<PathBuf> {
        let dir = aether_snapshots_dir();
        let mut items: Vec<PathBuf> = fs::read_dir(dir)
            .ok()
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
            .collect();
        items.sort();
        items.reverse();
        items
    }

    pub fn restore_snapshot(path: &Path) -> Result<Self, String> {
        let raw =
            fs::read_to_string(path).map_err(|e| format!("read snapshot {}: {e}", path.display()))?;
        let cfg: Self =
            toml::from_str(&raw).map_err(|e| format!("parse snapshot {}: {e}", path.display()))?;
        cfg.save()?;
        Ok(cfg)
    }
}

pub fn watch_config() -> Result<(RecommendedWatcher, mpsc::Receiver<notify::Result<Event>>), String>
{
    let dir = aether_config_dir();
    let _ = fs::create_dir_all(&dir);
    let (tx, rx) = mpsc::channel();
    let mut watcher =
        notify::recommended_watcher(tx).map_err(|e| format!("config watcher init failed: {e}"))?;
    watcher
        .watch(&dir, RecursiveMode::NonRecursive)
        .map_err(|e| format!("watch config dir failed: {e}"))?;
    Ok((watcher, rx))
}
