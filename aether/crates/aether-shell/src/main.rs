mod dropdowns;
mod overlays;
mod settings;
mod state;
mod unified_bar;

use aether_core::audio::{
    AudioState, query_audio_state, step_output_volume, toggle_mic_mute, toggle_output_mute,
};
use aether_core::config::{AetherConfig, watch_config};
use aether_core::dbus::{
    BatteryState, BluetoothState, MediaState, NetworkState, NotifEvent, SyncedLyrics,
    fetch_synced_lyrics, query_bluetooth_state, query_mpris, query_network_state,
    read_battery_state, run_notification_daemon,
};
use aether_core::hyprland::{
    HyprEvent, HyprSnapshot, apply_game_mode, apply_runtime_settings, apply_screen_shader,
    query_snapshot, run_event_listener, set_cursor_zoom, toggle_special_workspace,
};
use aether_core::ipc::{IpcRequest, IpcResponse};
use aether_core::ipc_socket_path;
use aether_core::spawn_bg;
use aether_core::system::{
    PickedColor, WeatherData, fetch_weather, read_telemetry, run_color_picker, run_screen_ocr,
    set_power_profile, step_brightness, take_screenshot, toggle_recording,
};
use aether_core::wallpaper::{
    apply_wallpaper, query_live_wallpaper, set_video_wallpaper_paused,
};
use gtk4::prelude::*;
use gtk4::{Application, CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;
use tokio::sync::{mpsc, oneshot};

use crate::overlays::{
    activate_lockscreen, build_desktop_widgets, build_dock, build_feedback_surfaces,
    build_keybinds_overlay, build_launcher, build_overview,
};
use crate::settings::build_settings_studio;
use crate::state::{AppState, DropdownKind, SharedState, notify_ui_refresh};
use crate::unified_bar::build_unified_bar;

enum ShellEvent {
    HyprUpdate(HyprSnapshot, bool),
    Notif(NotifEvent),
    Media(Option<MediaState>),
    Lyrics(String, Option<SyncedLyrics>),
    Weather(WeatherData),
    SysProbes {
        network: NetworkState,
        bluetooth: BluetoothState,
        audio: AudioState,
        battery: BatteryState,
        live_wallpaper: Option<PathBuf>,
    },
    ColorPicked(PickedColor),
    Osd(String, Option<f64>),
    ConfigDiskChanged,
    Ipc(IpcRequest, oneshot::Sender<IpcResponse>),
}

fn main() {
    // Mesa Iris OpenGL ES (ngl) avoids Intel Gen9.5 ANV Vulkan frame-pacing stutter with layer-shell blur.
    if std::env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: Called on the main thread before GTK/GLib spawns any worker threads.
        unsafe { std::env::set_var("GSK_RENDERER", "ngl") };
    }
    let app = Application::builder()
        .application_id("dev.aether.shell")
        .build();

    app.connect_activate(on_activate);
    app.run();
}

fn on_activate(app: &Application) {
    let css_provider = CssProvider::new();
    if let Some(display) = gdk4::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &css_provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let state: SharedState = Rc::new(RefCell::new(AppState::new(css_provider)));

    // Sync initial adaptive wallpaper palette & Hyprland settings off the GTK main thread.
    {
        let st = state.borrow();
        let cfg = st.config.clone();
        let pal = st.palette.clone();
        spawn_bg(move || {
            apply_runtime_settings(&cfg);
            aether_core::color::sync_system_themes(&cfg, &pal);
        });
    }

    // Build all shell surfaces
    let bar = build_unified_bar(app, Rc::clone(&state));
    let dock = build_dock(app, Rc::clone(&state));
    let launcher = build_launcher(app, Rc::clone(&state));
    let overview = build_overview(app, Rc::clone(&state));
    let keybinds = build_keybinds_overlay(app);
    let feedback = build_feedback_surfaces(app, Rc::clone(&state));
    let widgets_layer = build_desktop_widgets(app, Rc::clone(&state));
    let settings_studio = build_settings_studio(app, Rc::clone(&state));

    {
        let open_s = Rc::clone(&settings_studio.open_page);
        *bar.open_settings_cb.borrow_mut() = Some(Box::new(move |page| open_s(page)));
        let open_l = Rc::clone(&launcher.toggle);
        *bar.open_launcher_cb.borrow_mut() = Some(Box::new(move || open_l()));
    }

    {
        let mut st = state.borrow_mut();
        let bar_reb = Rc::clone(&bar.rebuild_ui);
        st.refresh_callbacks.push(Box::new(move || bar_reb()));
        let dock_reb = Rc::clone(&dock.rebuild);
        st.refresh_callbacks.push(Box::new(move || dock_reb()));
        let wid_reb = Rc::clone(&widgets_layer.rebuild);
        st.refresh_callbacks.push(Box::new(move || wid_reb()));
    }

    let hide_empty_flag = Arc::new(AtomicBool::new(state.borrow().config.workspaces.hide_empty));
    let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<ShellEvent>();
    spawn_background_runtime(
        ev_tx.clone(),
        &state.borrow().config,
        Arc::clone(&hide_empty_flag),
    );

    // Reactive GTK4 main-loop receiver (ZERO blocking I/O on GTK thread!)
    {
        let app_ref = app.clone();
        let st_ref = Rc::clone(&state);
        let bar_toggle = Rc::clone(&bar.toggle_dropdown);
        let bar_set = Rc::clone(&bar.set_dropdown);
        let bar_close = Rc::clone(&bar.close_dropdown);
        let launch_toggle = Rc::clone(&launcher.toggle);
        let overview_toggle = Rc::clone(&overview.toggle);
        let kb_toggle = Rc::clone(&keybinds.toggle);
        let settings_open = Rc::clone(&settings_studio.open_page);
        let settings_toggle = Rc::clone(&settings_studio.toggle);
        let show_osd = Rc::clone(&feedback.show_osd);
        let push_toast = Rc::clone(&feedback.push_toast);
        let show_color = Rc::clone(&feedback.show_color_pill);
        let ev_tx_cb = ev_tx.clone();

        glib::spawn_future_local(async move {
            while let Some(ev) = ev_rx.recv().await {
                match ev {
                    ShellEvent::HyprUpdate(snap, fs_changed) => {
                        {
                            let mut st = st_ref.borrow_mut();
                            st.hypr = snap;
                            st.sync_spectrum_lifecycle();
                            if fs_changed && st.config.wallpaper.video_pause_on_fullscreen {
                                let paused = st.hypr.has_fullscreen;
                                spawn_bg(move || set_video_wallpaper_paused(paused));
                            }
                        }
                        notify_ui_refresh(&st_ref);
                    }
                    ShellEvent::Notif(nev) => match nev {
                        NotifEvent::Received(n) => {
                            {
                                let mut st = st_ref.borrow_mut();
                                st.notifications.push(n.clone());
                                if st.notifications.len() > 40 {
                                    st.notifications.remove(0);
                                }
                            }
                            push_toast(n);
                            notify_ui_refresh(&st_ref);
                        }
                        NotifEvent::Closed(id) => {
                            st_ref.borrow_mut().notifications.retain(|n| n.id != id);
                            notify_ui_refresh(&st_ref);
                        }
                    },
                    ShellEvent::Media(media) => {
                        let need_lyrics = {
                            let mut st = st_ref.borrow_mut();
                            st.media = media.clone();
                            if let Some(ref m) = media {
                                let key = format!("{}::{}", m.artist, m.title);
                                if st.config.island.show_lyrics
                                    && !m.title.is_empty()
                                    && st.lyrics_track_key != key
                                {
                                    st.lyrics_track_key = key.clone();
                                    Some((key, m.artist.clone(), m.title.clone()))
                                } else {
                                    None
                                }
                            } else {
                                st.lyrics = None;
                                st.lyrics_track_key.clear();
                                None
                            }
                        };
                        if let Some((key, artist, title)) = need_lyrics {
                            let tx_l = ev_tx_cb.clone();
                            spawn_bg(move || {
                                let res = fetch_synced_lyrics(&artist, &title);
                                let _ = tx_l.send(ShellEvent::Lyrics(key, res));
                            });
                        }
                        notify_ui_refresh(&st_ref);
                    }
                    ShellEvent::Lyrics(key, lyr) => {
                        let mut st = st_ref.borrow_mut();
                        if st.lyrics_track_key == key {
                            st.lyrics = lyr;
                        }
                    }
                    ShellEvent::Weather(wx) => {
                        st_ref.borrow_mut().weather = Some(wx);
                        notify_ui_refresh(&st_ref);
                    }
                    ShellEvent::SysProbes {
                        network,
                        bluetooth,
                        audio,
                        battery,
                        live_wallpaper,
                    } => {
                        let wp_changed = {
                            let mut st = st_ref.borrow_mut();
                            if st.config.wallpaper.video_pause_on_battery
                                && battery.on_battery != st.battery.on_battery
                            {
                                let on_bat = battery.on_battery;
                                spawn_bg(move || set_video_wallpaper_paused(on_bat));
                            }
                            st.network = network;
                            st.bluetooth = bluetooth;
                            st.audio = audio;
                            st.battery = battery;

                            let changed = live_wallpaper.is_some()
                                && live_wallpaper != st.active_wallpaper
                                && st.config.palette.source == "wallpaper"
                                && st.config.wallpaper.auto_extract_palette;
                            if changed {
                                st.active_wallpaper = live_wallpaper.clone();
                                if let Some(ref p) = live_wallpaper {
                                    st.config.wallpaper.current = p.to_string_lossy().into_owned();
                                }
                                st.recompute_palette_and_css(true);
                            }
                            changed
                        };
                        if !st_ref.borrow().hypr.has_fullscreen || wp_changed {
                            notify_ui_refresh(&st_ref);
                        }
                    }
                    ShellEvent::ColorPicked(color) => {
                        show_color(color);
                    }
                    ShellEvent::Osd(msg, frac) => {
                        show_osd(msg, frac);
                    }
                    ShellEvent::ConfigDiskChanged => {
                        let fresh = AetherConfig::load();
                        let changed = st_ref.borrow().config != fresh;
                        if changed {
                            hide_empty_flag.store(fresh.workspaces.hide_empty, Ordering::Relaxed);
                            {
                                let mut st = st_ref.borrow_mut();
                                st.config = fresh;
                                st.recompute_palette_and_css(false);
                            }
                            notify_ui_refresh(&st_ref);
                        }
                    }
                    ShellEvent::Ipc(req, reply_tx) => {
                        let resp = handle_ipc_request(
                            req,
                            &app_ref,
                            &st_ref,
                            &bar_toggle,
                            &bar_set,
                            &bar_close,
                            &launch_toggle,
                            &overview_toggle,
                            &kb_toggle,
                            &settings_open,
                            &settings_toggle,
                            &show_osd,
                            &ev_tx_cb,
                        );
                        let _ = reply_tx.send(resp);
                    }
                }
            }
        });
    }

    // 1-second ultra-cheap local timer: ONLY updates clock minute & Pomodoro (zero subprocesses!)
    {
        let st_ref = Rc::clone(&state);
        let last_min = Rc::new(RefCell::new(String::new()));
        glib::timeout_add_seconds_local(1, move || {
            let cur_min = chrono::Local::now().format("%H:%M").to_string();
            let mut changed = false;
            if *last_min.borrow() != cur_min {
                *last_min.borrow_mut() = cur_min;
                changed = true;
            }
            {
                let mut st = st_ref.borrow_mut();
                if st.pomodoro_running {
                    if st.pomodoro_remaining_sec > 0 {
                        st.pomodoro_remaining_sec -= 1;
                    } else {
                        st.pomodoro_running = false;
                    }
                    changed = true;
                }
            }
            if changed {
                notify_ui_refresh(&st_ref);
            }
            glib::ControlFlow::Continue
        });
    }

    // 3-second ultra-cheap /proc + sysfs telemetry tick (pure file read, <0.2ms, zero forks!)
    {
        let st_ref = Rc::clone(&state);
        glib::timeout_add_seconds_local(3, move || {
            let should_refresh = {
                let mut st = st_ref.borrow_mut();
                if st.game_mode && st.config.power.game_mode_pause_visualizers {
                    false
                } else {
                    let snap = read_telemetry(&mut st.cpu_times);
                    st.push_telemetry_sample(snap);
                    !st.hypr.has_fullscreen
                }
            };
            if should_refresh {
                notify_ui_refresh(&st_ref);
            }
            glib::ControlFlow::Continue
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_ipc_request(
    req: IpcRequest,
    app: &Application,
    state: &SharedState,
    bar_toggle: &Rc<dyn Fn(DropdownKind)>,
    bar_set: &Rc<dyn Fn(DropdownKind)>,
    bar_close: &Rc<dyn Fn()>,
    launch_toggle: &Rc<dyn Fn()>,
    overview_toggle: &Rc<dyn Fn()>,
    kb_toggle: &Rc<dyn Fn()>,
    settings_open: &Rc<dyn Fn(Option<String>)>,
    settings_toggle: &Rc<dyn Fn()>,
    show_osd: &Rc<dyn Fn(String, Option<f64>)>,
    ev_tx: &mpsc::UnboundedSender<ShellEvent>,
) -> IpcResponse {
    match req {
        IpcRequest::Ping => IpcResponse::ok("pong"),
        IpcRequest::Status => {
            let st = state.borrow();
            IpcResponse::with_data(
                "running",
                serde_json::json!({
                    "theme_style": st.config.theme.style,
                    "color_mode": st.palette.mode,
                    "palette": st.palette.name,
                    "primary_hex": st.palette.primary.to_hex(),
                    "wallpaper": st.palette.wallpaper_path,
                    "active_workspace": st.hypr.active_workspace_id,
                    "visible_workspaces": st.hypr.workspaces.iter().map(|w| w.id).collect::<Vec<_>>(),
                    "wifi_enabled": st.network.wifi_enabled,
                    "wifi_signal": st.network.signal,
                    "dock_visibility": st.config.dock.visibility,
                    "zoom": st.zoom_factor,
                    "game_mode": st.game_mode,
                    "focus_mode": st.focus_mode,
                    "recording": st.recording,
                    "battery_percent": st.battery.percent,
                }),
            )
        }
        IpcRequest::Reload => {
            {
                let mut st = state.borrow_mut();
                st.config = AetherConfig::load();
                st.active_wallpaper = query_live_wallpaper(&st.config);
                st.recompute_palette_and_css(true);
                let cfg_c = st.config.clone();
                spawn_bg(move || apply_runtime_settings(&cfg_c));
            }
            notify_ui_refresh(state);
            IpcResponse::ok("reloaded")
        }
        IpcRequest::TogglePanel { panel } => {
            match panel.as_str() {
                "launcher" => launch_toggle(),
                "overview" => overview_toggle(),
                "keybinds" => kb_toggle(),
                "settings" => settings_toggle(),
                "dashboard" => bar_toggle(DropdownKind::Dashboard),
                "control-center" => bar_toggle(DropdownKind::ControlCenter),
                "calendar" => bar_toggle(DropdownKind::Calendar),
                "notifications" => bar_toggle(DropdownKind::Notifications),
                "audio" => bar_toggle(DropdownKind::AudioMixer),
                "clipboard" => bar_toggle(DropdownKind::Clipboard),
                "procmon" => bar_toggle(DropdownKind::ProcessMonitor),
                "island" => bar_toggle(DropdownKind::IslandDeck),
                "wallpaper" => settings_open(Some("wallpapers".to_string())),
                other => return IpcResponse::err(format!("unknown panel: {other}")),
            }
            IpcResponse::ok(format!("toggled {panel}"))
        }
        IpcRequest::OpenPanel { panel } => {
            match panel.as_str() {
                "wallpaper" => settings_open(Some("wallpapers".to_string())),
                "settings" => settings_open(None),
                "dashboard" => bar_set(DropdownKind::Dashboard),
                "control-center" => bar_set(DropdownKind::ControlCenter),
                "clipboard" => bar_set(DropdownKind::Clipboard),
                "notifications" => bar_set(DropdownKind::Notifications),
                "procmon" => bar_set(DropdownKind::ProcessMonitor),
                "launcher" => launch_toggle(),
                "overview" => overview_toggle(),
                "keybinds" => kb_toggle(),
                other => return IpcResponse::err(format!("unknown panel: {other}")),
            }
            IpcResponse::ok(format!("opened {panel}"))
        }
        IpcRequest::CloseAll => {
            bar_close();
            IpcResponse::ok("closed")
        }
        IpcRequest::OpenSettings { page } => {
            settings_open(page);
            IpcResponse::ok("settings opened")
        }
        IpcRequest::SetThemeStyle { style } => {
            {
                let mut st = state.borrow_mut();
                st.config.theme.style = style.clone();
                st.save_and_apply(true, false);
            }
            notify_ui_refresh(state);
            show_osd(format!("Style: {style}"), None);
            IpcResponse::ok(format!("style set to {style}"))
        }
        IpcRequest::SetPalette { name } => {
            {
                let mut st = state.borrow_mut();
                if name == "wallpaper" {
                    st.config.palette.source = "wallpaper".to_string();
                    st.active_wallpaper = query_live_wallpaper(&st.config);
                } else {
                    st.config.palette.source = "preset".to_string();
                    st.config.palette.preset = name.clone();
                }
                st.save_and_apply(false, true);
            }
            notify_ui_refresh(state);
            let pri = state.borrow().palette.primary.to_hex();
            show_osd(format!("Palette: {name} ({pri})"), None);
            IpcResponse::ok(format!("palette set to {name} (primary {pri})"))
        }
        IpcRequest::SetColorMode { mode } => {
            {
                let mut st = state.borrow_mut();
                st.config.theme.mode = if mode == "light" {
                    "light".to_string()
                } else {
                    "dark".to_string()
                };
                st.save_and_apply(false, true);
            }
            notify_ui_refresh(state);
            IpcResponse::ok(format!("mode set to {mode}"))
        }
        IpcRequest::SetWallpaper { path } => {
            let p = PathBuf::from(&path);
            let cfg = state.borrow().config.clone();
            if let Err(err) = apply_wallpaper(&cfg, &p) {
                return IpcResponse::err(err);
            }
            {
                let mut st = state.borrow_mut();
                st.config.wallpaper.current = path.clone();
                st.active_wallpaper = Some(p);
                st.config.palette.source = "wallpaper".to_string();
                st.save_and_apply(false, true);
            }
            notify_ui_refresh(state);
            let pri = state.borrow().palette.primary.to_hex();
            show_osd(format!("Wallpaper synced ({pri})"), None);
            IpcResponse::with_data("wallpaper updated", serde_json::json!({ "primary": pri }))
        }
        IpcRequest::SyncWallpaper => {
            {
                let mut st = state.borrow_mut();
                st.config.palette.source = "wallpaper".to_string();
                st.active_wallpaper = query_live_wallpaper(&st.config);
                st.save_and_apply(false, true);
            }
            notify_ui_refresh(state);
            let st = state.borrow();
            IpcResponse::with_data(
                "synced from live wallpaper",
                serde_json::json!({
                    "wallpaper": st.palette.wallpaper_path,
                    "primary": st.palette.primary.to_hex(),
                    "secondary": st.palette.secondary.to_hex(),
                }),
            )
        }
        IpcRequest::SetShader { name } => {
            let sh = name.clone();
            {
                let mut st = state.borrow_mut();
                st.config.shaders.active = name.clone();
                let _ = st.config.save();
            }
            spawn_bg(move || {
                let _ = apply_screen_shader(&sh);
            });
            show_osd(format!("Shader: {name}"), None);
            IpcResponse::ok(format!("shader set to {name}"))
        }
        IpcRequest::Zoom { action } => {
            let next = {
                let mut st = state.borrow_mut();
                let step = st.config.display_zoom.step_sensitivity;
                let max_z = st.config.display_zoom.max_zoom;
                let z = match action.as_str() {
                    "in" => (st.zoom_factor + step).clamp(1.0, max_z),
                    "out" => (st.zoom_factor - step).clamp(1.0, max_z),
                    _ => 1.0,
                };
                st.zoom_factor = z;
                z
            };
            spawn_bg(move || {
                let _ = set_cursor_zoom(next);
            });
            notify_ui_refresh(state);
            show_osd(format!("Zoom {next:.2}x"), Some((next - 1.0) / 3.0));
            IpcResponse::ok(format!("zoom {next:.2}x"))
        }
        IpcRequest::Volume { action } => {
            match action.as_str() {
                "raise" => {
                    let v = step_output_volume(5);
                    state.borrow_mut().audio.output_volume = v;
                    show_osd(format!("Volume {v:.0}%"), Some(v / 100.0));
                }
                "lower" => {
                    let v = step_output_volume(-5);
                    state.borrow_mut().audio.output_volume = v;
                    show_osd(format!("Volume {v:.0}%"), Some(v / 100.0));
                }
                "mute" => {
                    let m = toggle_output_mute();
                    state.borrow_mut().audio.output_muted = m;
                    show_osd(
                        if m { "Output Muted".to_string() } else { "Output Unmuted".to_string() },
                        None,
                    );
                }
                "mic-mute" => {
                    let m = toggle_mic_mute();
                    state.borrow_mut().audio.mic_muted = m;
                    show_osd(
                        if m { "Mic Muted".to_string() } else { "Mic Active".to_string() },
                        None,
                    );
                }
                _ => {}
            }
            notify_ui_refresh(state);
            IpcResponse::ok("volume updated")
        }
        IpcRequest::Brightness { action } => {
            let pct = if action == "raise" {
                step_brightness(5)
            } else {
                step_brightness(-5)
            };
            state.borrow_mut().telemetry.brightness_percent = pct;
            show_osd(format!("Brightness {pct:.0}%"), Some(pct / 100.0));
            IpcResponse::ok(format!("brightness {pct:.0}%"))
        }
        IpcRequest::ToggleGameMode => {
            let (enabled, cfg, saved_copy) = {
                let mut st = state.borrow_mut();
                st.game_mode = !st.game_mode;
                st.sync_spectrum_lifecycle();
                (st.game_mode, st.config.clone(), st.saved_visual.clone())
            };
            spawn_bg(move || {
                let mut tmp = saved_copy;
                apply_game_mode(enabled, &cfg, &mut tmp);
                set_power_profile(if enabled {
                    "performance"
                } else {
                    &cfg.power.power_profile
                });
            });
            notify_ui_refresh(state);
            show_osd(
                if enabled { "GAME MODE ON".to_string() } else { "GAME MODE OFF".to_string() },
                None,
            );
            IpcResponse::ok(format!("game_mode={enabled}"))
        }
        IpcRequest::ToggleFocusMode => {
            let (enabled, shader_to_apply) = {
                let mut st = state.borrow_mut();
                st.focus_mode = !st.focus_mode;
                if st.focus_mode && st.config.power.focus_mode_link_pomodoro {
                    st.pomodoro_running = true;
                }
                let sh = if st.focus_mode && st.config.power.focus_mode_grayscale {
                    "grayscale".to_string()
                } else {
                    st.config.shaders.active.clone()
                };
                (st.focus_mode, sh)
            };
            spawn_bg(move || {
                let _ = apply_screen_shader(&shader_to_apply);
            });
            notify_ui_refresh(state);
            show_osd(
                if enabled { "FOCUS MODE ON".to_string() } else { "FOCUS MODE OFF".to_string() },
                None,
            );
            IpcResponse::ok(format!("focus_mode={enabled}"))
        }
        IpcRequest::Lock => {
            activate_lockscreen(app, Rc::clone(state));
            IpcResponse::ok("locked")
        }
        IpcRequest::Screenshot { mode, edit } => {
            let tx_c = ev_tx.clone();
            spawn_bg(move || match take_screenshot(&mode, edit) {
                Ok(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let _ = tx_c.send(ShellEvent::Osd(format!("Saved {name}"), None));
                }
                Err(e) => {
                    let _ = tx_c.send(ShellEvent::Osd(e, None));
                }
            });
            IpcResponse::ok("screenshot triggered")
        }
        IpcRequest::RecordToggle { audio } => match toggle_recording(audio) {
            Ok(active) => {
                state.borrow_mut().recording = active;
                notify_ui_refresh(state);
                show_osd(
                    if active { "Recording Started".to_string() } else { "Recording Saved".to_string() },
                    None,
                );
                IpcResponse::ok(format!("recording={active}"))
            }
            Err(e) => IpcResponse::err(e),
        },
        IpcRequest::Ocr => {
            let tx_c = ev_tx.clone();
            spawn_bg(move || match run_screen_ocr() {
                Ok(text) => {
                    let preview: String = text.chars().take(42).collect();
                    let _ = tx_c.send(ShellEvent::Osd(format!("OCR Copied: {preview}"), None));
                }
                Err(e) => {
                    let _ = tx_c.send(ShellEvent::Osd(e, None));
                }
            });
            IpcResponse::ok("ocr triggered")
        }
        IpcRequest::ColorPicker => {
            let tx_c = ev_tx.clone();
            spawn_bg(move || match run_color_picker() {
                Ok(picked) => {
                    let _ = tx_c.send(ShellEvent::ColorPicked(picked));
                }
                Err(e) => {
                    let _ = tx_c.send(ShellEvent::Osd(e, None));
                }
            });
            IpcResponse::ok("color picker triggered")
        }
        IpcRequest::Scratchpad { name } => {
            let target = if name.is_empty() {
                state.borrow().config.hyprland.scratchpad_name.clone()
            } else {
                name
            };
            let t_bg = target.clone();
            spawn_bg(move || {
                let _ = toggle_special_workspace(&t_bg);
            });
            IpcResponse::ok(format!("toggled scratchpad {target}"))
        }
        IpcRequest::Pomodoro { action } => {
            {
                let mut st = state.borrow_mut();
                match action.as_str() {
                    "reset" => {
                        st.pomodoro_running = false;
                        st.pomodoro_remaining_sec = 25 * 60;
                    }
                    _ => st.pomodoro_running = !st.pomodoro_running,
                }
            }
            notify_ui_refresh(state);
            IpcResponse::ok("pomodoro updated")
        }
        IpcRequest::NotifyOsd { label, value, .. } => {
            show_osd(label, value);
            IpcResponse::ok("osd shown")
        }
        IpcRequest::Rollback { snapshot } => {
            let target = if let Some(name) = snapshot {
                AetherConfig::list_snapshots()
                    .into_iter()
                    .find(|p| p.to_string_lossy().contains(&name))
            } else {
                AetherConfig::list_snapshots().into_iter().next()
            };
            let Some(path) = target else {
                return IpcResponse::err("no saved snapshot found");
            };
            match AetherConfig::restore_snapshot(&path) {
                Ok(cfg) => {
                    {
                        let mut st = state.borrow_mut();
                        st.config = cfg;
                        st.save_and_apply(true, true);
                    }
                    notify_ui_refresh(state);
                    IpcResponse::ok(format!("rolled back to {}", path.display()))
                }
                Err(e) => IpcResponse::err(e),
            }
        }
    }
}

fn spawn_background_runtime(
    ev_tx: mpsc::UnboundedSender<ShellEvent>,
    init_cfg: &AetherConfig,
    hide_empty_flag: Arc<AtomicBool>,
) {
    let wx_loc = init_cfg.dashboard.weather_location.clone();
    let wx_lat = init_cfg.dashboard.weather_lat;
    let wx_lon = init_cfg.dashboard.weather_lon;
    let wx_units = init_cfg.dashboard.weather_units.clone();

    // Config file watcher thread: strictly reacts to Modify/Create events (NEVER Access/Read!)
    // so reading config.toml can never create a self-triggering inotify spin loop.
    {
        let tx_w = ev_tx.clone();
        thread::spawn(move || {
            let Ok((_watcher, rx)) = watch_config() else {
                return;
            };
            let mut last_sent = std::time::Instant::now() - Duration::from_secs(5);
            for ev in rx.into_iter().flatten() {
                let is_write = ev.kind.is_modify() || ev.kind.is_create();
                if !is_write {
                    continue;
                }
                if ev
                    .paths
                    .iter()
                    .any(|p| p.file_name().and_then(|n| n.to_str()) == Some("config.toml"))
                    && last_sent.elapsed() >= Duration::from_millis(250)
                {
                    last_sent = std::time::Instant::now();
                    let _ = tx_w.send(ShellEvent::ConfigDiskChanged);
                }
            }
        });
    }

    // Weather periodic background fetcher
    {
        let tx_wx = ev_tx.clone();
        thread::spawn(move || loop {
            if let Ok(data) = fetch_weather(&wx_loc, wx_lat, wx_lon, &wx_units) {
                let _ = tx_wx.send(ShellEvent::Weather(data));
            }
            thread::sleep(Duration::from_secs(1800));
        });
    }

    // Background system probe thread: runs nmcli/bluetoothctl/wpctl/pactl/awww OFF the GTK UI thread!
    // Fires immediately at startup (fixes false Wi-Fi slash!) then refreshes every 8 seconds.
    {
        let tx_sys = ev_tx.clone();
        let cfg_probe = init_cfg.clone();
        thread::spawn(move || loop {
            let network = query_network_state();
            let bluetooth = query_bluetooth_state();
            let audio = query_audio_state();
            let battery = read_battery_state();
            let live_wallpaper = query_live_wallpaper(&cfg_probe);
            if tx_sys
                .send(ShellEvent::SysProbes {
                    network,
                    bluetooth,
                    audio,
                    battery,
                    live_wallpaper,
                })
                .is_err()
            {
                break;
            }
            thread::sleep(Duration::from_secs(8));
        });
    }

    // Main async Tokio runtime: Hyprland IPC, DBus Notifications + MPRIS, local UNIX IPC server
    thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
        else {
            return;
        };

        rt.block_on(async move {
            // 1. Hyprland .socket2.sock listener coalescing rapid event bursts into one snapshot
            {
                let (htx, mut hrx) = mpsc::unbounded_channel();
                tokio::spawn(run_event_listener(htx));
                let tx_h = ev_tx.clone();
                let hide_flag = Arc::clone(&hide_empty_flag);
                tokio::spawn(async move {
                    while let Some(first_ev) = hrx.recv().await {
                        let mut fs_changed = matches!(first_ev, HyprEvent::FullscreenChanged(_));
                        // Drain bursty events emitted within the same 16ms compositor frame.
                        tokio::time::sleep(Duration::from_millis(16)).await;
                        while let Ok(extra) = hrx.try_recv() {
                            if matches!(extra, HyprEvent::FullscreenChanged(_)) {
                                fs_changed = true;
                            }
                        }
                        let hide_empty = hide_flag.load(Ordering::Relaxed);
                        let snap = tokio::task::spawn_blocking(move || query_snapshot(hide_empty))
                            .await
                            .unwrap_or_else(|_| query_snapshot(hide_empty));
                        if tx_h.send(ShellEvent::HyprUpdate(snap, fs_changed)).is_err() {
                            break;
                        }
                    }
                });
            }

            // 2. Native DBus Notifications server + MPRIS observer
            {
                let (ntx, mut nrx) = mpsc::unbounded_channel();
                let tx_n = ev_tx.clone();
                tokio::spawn(async move {
                    while let Some(ev) = nrx.recv().await {
                        if tx_n.send(ShellEvent::Notif(ev)).is_err() {
                            break;
                        }
                    }
                });

                let tx_m = ev_tx.clone();
                tokio::spawn(async move {
                    let _notif_conn = run_notification_daemon(ntx).await.ok();
                    if let Ok(conn) = zbus::Connection::session().await {
                        let mut last_key = String::new();
                        loop {
                            let media = query_mpris(&conn).await;
                            let key = media
                                .as_ref()
                                .map(|m| {
                                    format!(
                                        "{}|{}|{}",
                                        m.status,
                                        m.title,
                                        m.position_us / 3_000_000
                                    )
                                })
                                .unwrap_or_default();
                            if key != last_key {
                                last_key = key;
                                let _ = tx_m.send(ShellEvent::Media(media));
                            }
                            tokio::time::sleep(Duration::from_secs(2)).await;
                        }
                    }
                });
            }

            // 3. Local UNIX IPC server for instant `aether` CLI commands
            let sock = ipc_socket_path();
            if let Some(parent) = sock.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::remove_file(&sock);
            let Ok(listener) = UnixListener::bind(&sock) else {
                return;
            };

            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    continue;
                };
                let tx_ipc = ev_tx.clone();
                tokio::spawn(async move {
                    let (reader_half, mut writer_half) = stream.into_split();
                    let mut lines = BufReader::new(reader_half).lines();
                    if let Ok(Some(line)) = lines.next_line().await {
                        let resp = match serde_json::from_str::<IpcRequest>(line.trim()) {
                            Ok(req) => {
                                let (rtx, rrx) = oneshot::channel();
                                if tx_ipc.send(ShellEvent::Ipc(req, rtx)).is_ok() {
                                    rrx.await
                                        .unwrap_or_else(|_| IpcResponse::err("shell closed"))
                                } else {
                                    IpcResponse::err("shell unavailable")
                                }
                            }
                            Err(e) => IpcResponse::err(format!("invalid request: {e}")),
                        };
                        if let Ok(mut raw) = serde_json::to_string(&resp) {
                            raw.push('\n');
                            let _ = writer_half.write_all(raw.as_bytes()).await;
                        }
                    }
                });
            }
        });
    });
}
