use aether_core::audio::{
    apply_eq_preset, set_balance_and_mono, set_default_sink, set_default_source, set_mic_boost,
};
use aether_core::config::AetherConfig;
use aether_core::dbus::set_thinkpad_charge_threshold;
use aether_core::hyprland::{apply_game_mode, apply_screen_shader, set_cursor_zoom};
use aether_core::system::{
    apply_terminal_configs, copy_text, dotfiles_git_status, set_night_light, set_power_profile,
};
use aether_ui::widgets::{
    make_dropdown_row, make_section_card, make_slider_row, make_toggle_row,
};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Entry, FlowBox, Label, Orientation};
use std::rc::Rc;

use crate::state::{SharedState, notify_ui_refresh};

// Page 18: Desktop Widgets Studio
pub fn page_widgets(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let wc = state.borrow().config.widgets.clone();

    let card = make_section_card("Wallpaper-Layer Desktop Widgets", None);
    card.append(&make_toggle_row("Typography Clock Widget", "Minimal clock and date rendered on the background layer.", wc.show_clock, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.show_clock = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_toggle_row("Weather Summary Widget", "Compact live temperature and condition card.", wc.show_weather, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.show_weather = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_toggle_row("Spinning Vinyl Media Widget", "Shows active MPRIS track beside a vinyl disc badge.", wc.show_vinyl, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.show_vinyl = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_toggle_row("System Telemetry Strip", "Ambient CPU, RAM, and temperature readout.", wc.show_telemetry, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.show_telemetry = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_toggle_row("Quick Sticky Note", "Pinned scratch note persisted in config.toml.", wc.show_notes, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.show_notes = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Widgets Opacity", 0.30, 1.0, 0.05, wc.opacity, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.opacity = v;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));

    let note_entry = Entry::builder().text(&wc.note_text).placeholder_text("Sticky note text...").build();
    {
        let st_c = Rc::clone(&state);
        note_entry.connect_changed(move |e| {
            {
                let mut st = st_c.borrow_mut();
                st.config.widgets.note_text = e.text().to_string();
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        });
    }
    card.append(&note_entry);
    root.append(&card);
    root
}

// Page 19: Animations & Motion Studio
pub fn page_animations(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let ac = state.borrow().config.animations.clone();

    let card = make_section_card("Hyprland & Shell Motion Physics", None);
    card.append(&make_dropdown_row("Motion Curve Preset", &["snappy", "silk", "spring", "linear", "disabled"], &ac.curve_preset, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.animations.curve_preset = val;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Master Animation Speed", 0.2, 2.0, 0.1, ac.master_speed, "x", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.animations.master_speed = v;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_dropdown_row("Window Open/Close Style", &["popin", "slide", "fade"], &ac.windows_anim, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.animations.windows_anim = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_dropdown_row("Workspace Transition", &["slide", "slidevert", "fade"], &ac.workspaces_anim, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.animations.workspaces_anim = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row(
        "Intel UHD 620 60Hz Performance Guard",
        "Caps blur radius/passes and culls hidden spectrum loops for locked 60 FPS.",
        ac.uhd620_guard,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.animations.uhd620_guard = on;
                st.save_and_apply(true, false);
            }
        },
    ));
    root.append(&card);
    root
}

// Page 20: Hyprland Window & Layout Engine
pub fn page_hyprland(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let hc = state.borrow().config.hyprland.clone();

    let card = make_section_card("Hyprland Tiling, Gaps & Borders", None);
    card.append(&make_dropdown_row("Active Tiling Layout", &["dwindle", "master"], &hc.layout, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.layout = val;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Inner Gaps", 0.0, 24.0, 1.0, f64::from(hc.gaps_in), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.gaps_in = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Outer Gaps", 0.0, 36.0, 1.0, f64::from(hc.gaps_out), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.gaps_out = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Border Thickness", 0.0, 6.0, 1.0, f64::from(hc.border_size), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.border_size = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Border Gradient Angle", 0.0, 360.0, 15.0, f64::from(hc.border_gradient_angle), "deg", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.border_gradient_angle = v.round() as i32;
            st.save_and_apply(false, true);
        }
    }));
    card.append(&make_toggle_row("Window Drop Shadows", "Subtle elevation shadow behind floating and tiled surfaces.", hc.drop_shadows, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.drop_shadows = on;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Follow Mouse Mode (0–3)", 0.0, 3.0, 1.0, f64::from(hc.follow_mouse), "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.hyprland.follow_mouse = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    root.append(&card);
    root
}

// Page 21: Screen Shaders & Color Grading
pub fn page_shaders(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let sc = state.borrow().config.shaders.clone();

    let shaders = [
        ("normal", "Normal", "Unmodified sRGB output"),
        ("vibrance", "Vibrance Boost", "Adaptive saturation boost preserving skin tones"),
        ("warm", "Warm Cinema", "Amber cinema temperature grading"),
        ("blue-light", "Blue-Light Filter", "Reduces high-energy blue channel emission"),
        ("grayscale", "Grayscale Deep Focus", "Monochrome luminance grading for distraction-free focus"),
        ("high-contrast", "High Contrast", "Crisp S-curve luminance contrast boost"),
        ("crt", "Retro CRT", "Subtle scanlines and phosphor vignette"),
        ("colorblind", "Colorblind Assist", "Daltonization contrast shift"),
    ];

    let card = make_section_card("Live GLSL Screen Shaders", Some("Applies directly to Hyprland's compositor post-processing pipeline."));
    let flow = FlowBox::new();
    flow.set_max_children_per_line(2);
    flow.set_column_spacing(10);
    flow.set_row_spacing(10);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    for (id, label, desc) in shaders {
        let btn = Button::new();
        btn.add_css_class(if sc.active == id {
            "aether-btn-accent"
        } else {
            "aether-card"
        });
        let v = GtkBox::new(Orientation::Vertical, 4);
        let l = Label::new(Some(label));
        l.set_halign(Align::Start);
        l.add_css_class("aether-title");
        let d = Label::new(Some(desc));
        d.set_halign(Align::Start);
        d.set_wrap(true);
        d.add_css_class("aether-muted");
        v.append(&l);
        v.append(&d);
        btn.set_child(Some(&v));

        let id_s = id.to_string();
        let st_c = Rc::clone(&state);
        btn.connect_clicked(move |_| {
            if apply_screen_shader(&id_s).is_ok() {
                let mut st = st_c.borrow_mut();
                st.config.shaders.active = id_s.clone();
                let _ = st.config.save();
            }
        });
        flow.insert(&btn, -1);
    }
    card.append(&flow);
    card.append(&make_slider_row("Shader Grading Intensity", 0.1, 1.0, 0.05, sc.intensity, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.shaders.intensity = v;
            let _ = st.config.save();
        }
    }));
    root.append(&card);
    root
}

// Page 22: Adaptive Zoom & Display Studio
pub fn page_zoom_display(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let dz = state.borrow().config.display_zoom.clone();

    let zoom_card = make_section_card("Adaptive Display Zoom (`SUPER+SHIFT+Scroll` / `SUPER+SHIFT+Z`)", None);
    zoom_card.append(&make_slider_row("Maximum Zoom Level", 1.5, 6.0, 0.25, dz.max_zoom, "x", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.display_zoom.max_zoom = v;
            let _ = st.config.save();
        }
    }));
    zoom_card.append(&make_slider_row("Zoom Step Sensitivity", 0.10, 0.75, 0.05, dz.step_sensitivity, "x", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.display_zoom.step_sensitivity = v;
            let _ = st.config.save();
        }
    }));
    zoom_card.append(&make_toggle_row("Show Top Bar Zoom HUD Pill", "Displays active zoom multiplier badge with click-to-reset.", dz.show_hud_pill, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.display_zoom.show_hud_pill = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));

    let test_row = GtkBox::new(Orientation::Horizontal, 8);
    for (lbl, delta) in [("Zoom In (+)", 1.0), ("Zoom Out (-)", -1.0), ("Reset (1.0x)", 0.0)] {
        let b = Button::with_label(lbl);
        b.add_css_class("aether-btn");
        let st_c = Rc::clone(&state);
        b.connect_clicked(move |_| {
            let next = {
                let mut st = st_c.borrow_mut();
                let step = st.config.display_zoom.step_sensitivity;
                let max_z = st.config.display_zoom.max_zoom;
                let z = if delta == 0.0 {
                    1.0
                } else {
                    (st.zoom_factor + delta * step).clamp(1.0, max_z)
                };
                st.zoom_factor = z;
                z
            };
            let _ = set_cursor_zoom(next);
            notify_ui_refresh(&st_c);
        });
        test_row.append(&b);
    }
    zoom_card.append(&test_row);
    root.append(&zoom_card);

    let sun_card = make_section_card("Monitor & hyprsunset Auto-Schedule", None);
    let mon_info = Label::new(Some(&format!(
        "Active Output: {}   ({}x{} @ 60Hz, scale {:.1}x)",
        state.borrow().hypr.monitor_name,
        state.borrow().hypr.monitor_width,
        state.borrow().hypr.monitor_height,
        dz.monitor_scale
    )));
    mon_info.set_halign(Align::Start);
    mon_info.add_css_class("aether-mono");
    sun_card.append(&mon_info);

    sun_card.append(&make_toggle_row("Automatic Sunrise/Sunset Gamma Schedule", "Automatically activate warm gamma during night hours.", dz.sunset_auto_schedule, {
        let st_c = Rc::clone(&state);
        move |on| {
            let temp = {
                let mut st = st_c.borrow_mut();
                st.config.display_zoom.sunset_auto_schedule = on;
                let _ = st.config.save();
                st.config.display_zoom.sunset_night_temp
            };
            if on {
                let hr = chrono::Local::now().format("%H").to_string().parse::<u32>().unwrap_or(12);
                let cfg = st_c.borrow().config.display_zoom.clone();
                let is_night = hr >= cfg.sunset_start_hour || hr < cfg.sunset_end_hour;
                set_night_light(is_night, temp);
            }
        }
    }));
    sun_card.append(&make_slider_row("Night Gamma Temperature", 2500.0, 5500.0, 100.0, f64::from(dz.sunset_night_temp), "K", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.display_zoom.sunset_night_temp = v.round() as i32;
            let _ = st.config.save();
        }
    }));
    root.append(&sun_card);
    root
}

// Page 23: Input, Touchpad & Touchscreen Studio
pub fn page_input(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let ic = state.borrow().config.input.clone();

    let card = make_section_card("Touchpad, Touchscreen & Keyboard", None);
    card.append(&make_slider_row("Pointer / Touchpad Sensitivity", -0.8, 0.8, 0.05, ic.touchpad_sensitivity, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.input.touchpad_sensitivity = v;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_toggle_row("Natural Scroll", "Content follows finger movement direction.", ic.natural_scroll, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.input.natural_scroll = on;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_toggle_row("Tap-to-Click", "Single finger tap registers primary click.", ic.tap_to_click, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.input.tap_to_click = on;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_toggle_row("Touchscreen Top-Edge Swipe -> Dashboard", "Swipe downward from the Top Bar to reveal the Unified Dashboard.", ic.edge_swipe_dashboard, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.input.edge_swipe_dashboard = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Touchscreen Right-Edge Swipe -> Control Center", "Swipe down or inward from top-right to open Control Center.", ic.edge_swipe_control, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.input.edge_swipe_control = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Keyboard Repeat Rate", 15.0, 75.0, 5.0, f64::from(ic.kb_repeat_rate), "/s", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.input.kb_repeat_rate = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Keyboard Repeat Delay", 140.0, 600.0, 20.0, f64::from(ic.kb_repeat_delay), "ms", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.input.kb_repeat_delay = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_dropdown_row("CapsLock Remap", &["none", "escape", "ctrl", "super"], &ic.capslock_remap, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.input.capslock_remap = val;
            st.save_and_apply(true, false);
        }
    }));
    root.append(&card);
    root
}

// Page 24: Audio & PipeWire Engine
pub fn page_audio(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let audio_now = aether_core::audio::query_audio_state();
    state.borrow_mut().audio = audio_now.clone();
    let ac = state.borrow().config.audio.clone();

    let card = make_section_card("PipeWire Engine, Balance & EQ", None);
    card.append(&make_slider_row("L / R Stereo Balance", -1.0, 1.0, 0.05, ac.balance, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let (vol, mono) = {
                let mut st = st_c.borrow_mut();
                st.config.audio.balance = v;
                let _ = st.config.save();
                (st.audio.output_volume, st.config.audio.mono)
            };
            set_balance_and_mono(vol, v, mono);
        }
    }));
    card.append(&make_toggle_row("Mono Downmix", "Equalize left and right output gain.", ac.mono, {
        let st_c = Rc::clone(&state);
        move |on| {
            let (vol, bal) = {
                let mut st = st_c.borrow_mut();
                st.config.audio.mono = on;
                let _ = st.config.save();
                (st.audio.output_volume, st.config.audio.balance)
            };
            set_balance_and_mono(vol, bal, on);
        }
    }));
    card.append(&make_dropdown_row("EQ Preset", &["flat", "bass", "vocal", "clarity", "studio", "night"], &ac.eq_preset, {
        let st_c = Rc::clone(&state);
        move |val| {
            apply_eq_preset(&val);
            let mut st = st_c.borrow_mut();
            st.config.audio.eq_preset = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Microphone Gain Boost (125%)", "Boost default capture source level.", ac.mic_boost, {
        let st_c = Rc::clone(&state);
        move |on| {
            set_mic_boost(on);
            let mut st = st_c.borrow_mut();
            st.config.audio.mic_boost = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Visualizer Sensitivity", 0.5, 2.0, 0.1, ac.visualizer_sensitivity, "x", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.audio.visualizer_sensitivity = v;
            let _ = st.config.save();
        }
    }));
    root.append(&card);

    let dev_card = make_section_card("Output & Input Devices", None);
    for sink in &audio_now.sinks {
        let b = Button::with_label(&format!(
            "Out: {}{}",
            sink.description,
            if sink.is_default { "  [Default]" } else { "" }
        ));
        b.add_css_class(if sink.is_default { "aether-btn-accent" } else { "aether-btn" });
        let n = sink.name.clone();
        b.connect_clicked(move |_| set_default_sink(&n));
        dev_card.append(&b);
    }
    for src in &audio_now.sources {
        let b = Button::with_label(&format!(
            "In: {}{}",
            src.description,
            if src.is_default { "  [Default]" } else { "" }
        ));
        b.add_css_class(if src.is_default { "aether-btn-accent" } else { "aether-btn" });
        let n = src.name.clone();
        b.connect_clicked(move |_| set_default_source(&n));
        dev_card.append(&b);
    }
    root.append(&dev_card);
    root
}

// Page 25: Terminal & CLI Customization (Kitty, Ghostty, Fish, Starship, Fastfetch, Btop)
pub fn page_terminal(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let tc = state.borrow().config.terminal.clone();

    let preview_card = make_section_card("Terminal & Prompt Live Specimen", None);
    let mock = Label::new(Some(
        "~/aether-dots main > fastfetch --logo arch_small\nOS: CachyOS Linux x86_64  |  WM: Hyprland  |  Shell: fish  |  Theme: Aether OKLCH",
    ));
    mock.add_css_class("aether-mono");
    mock.set_halign(Align::Start);
    preview_card.append(&mock);
    root.append(&preview_card);

    let card = make_section_card("Kitty, Ghostty, Starship & Fastfetch", None);
    card.append(&make_slider_row("Terminal Font Size", 8.0, 20.0, 0.5, tc.font_size, "pt", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.font_size = v;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Background Opacity", 0.50, 1.0, 0.02, tc.background_opacity, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.background_opacity = v;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Window Padding", 0.0, 28.0, 2.0, f64::from(tc.window_padding), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.window_padding = v.round() as i32;
            let _ = st.config.save();
        }
    }));
    card.append(&make_dropdown_row("Cursor Shape", &["beam", "block", "underline"], &tc.cursor_shape, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.cursor_shape = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Cursor Blink & Smooth Trail", "Enable Kitty cursor trail and blinking cursor.", tc.cursor_trail, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.cursor_blink = on;
            st.config.terminal.cursor_trail = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_dropdown_row("Starship Prompt Preset", &["minimal", "powerline", "pure"], &tc.starship_preset, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.starship_preset = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_dropdown_row("Fastfetch Logo Art", &["arch_small", "cachyos_small", "none"], &tc.fastfetch_art, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.fastfetch_art = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Auto-Sync Palette With Aether", "Keep Kitty, Ghostty, Fish, and Btop colors locked to active palette.", tc.sync_palette, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.terminal.sync_palette = on;
            let _ = st.config.save();
        }
    }));

    let apply_btn = Button::with_label("Write Kitty, Ghostty, Starship & Fastfetch Configs");
    apply_btn.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        apply_btn.connect_clicked(move |b| {
            let st = st_c.borrow();
            apply_terminal_configs(&st.config);
            drop(st);
            st_c.borrow_mut().recompute_palette_and_css(true);
            b.set_label("Terminal & CLI Configs Synced");
        });
    }
    card.append(&apply_btn);
    root.append(&card);
    root
}

// Page 26: Power, Game Mode, ThinkPad Battery Health & GitHub Dotfiles
pub fn page_power_dotfiles(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let (pc, bat, game_on, focus_on) = {
        let st = state.borrow();
        (
            st.config.power.clone(),
            st.battery.clone(),
            st.game_mode,
            st.focus_mode,
        )
    };

    // ThinkPad Battery Health Guard
    let bat_card = make_section_card(
        "ThinkPad Battery Health Guard",
        Some("Direct sysfs readout from /sys/class/power_supply/BAT0 with conservation charge limit control."),
    );
    let thresh_str = bat
        .charge_threshold
        .map(|v| format!("{v}%"))
        .unwrap_or_else(|| "Unsupported".to_string());
    let bat_lbl = Label::new(Some(&format!(
        "Charge: {:.0}%  |  Draw: {:.2}W  |  Health: {:.1}%  |  Cycles: {}  |  End Threshold: {}",
        bat.percent, bat.power_watts, bat.health_percent, bat.cycle_count, thresh_str
    )));
    bat_lbl.set_halign(Align::Start);
    bat_lbl.add_css_class("aether-mono");
    bat_card.append(&bat_lbl);

    let bat_row = GtkBox::new(Orientation::Horizontal, 8);
    let c80 = Button::with_label("80% Conservation Mode");
    c80.add_css_class("aether-btn-accent");
    c80.connect_clicked({
        let st_c = Rc::clone(&state);
        move |b| match set_thinkpad_charge_threshold(80) {
            Ok(()) => {
                st_c.borrow_mut().battery.charge_threshold = Some(80);
                b.set_label("Threshold: 80%");
            }
            Err(e) => b.set_label(&e),
        }
    });
    let c100 = Button::with_label("100% Full Charge Mode");
    c100.add_css_class("aether-btn");
    c100.connect_clicked({
        let st_c = Rc::clone(&state);
        move |b| match set_thinkpad_charge_threshold(100) {
            Ok(()) => {
                st_c.borrow_mut().battery.charge_threshold = Some(100);
                b.set_label("Threshold: 100%");
            }
            Err(e) => b.set_label(&e),
        }
    });
    bat_row.append(&c80);
    bat_row.append(&c100);
    bat_card.append(&bat_row);
    root.append(&bat_card);

    // Game Mode & Deep Focus Mode Rules
    let mode_card = make_section_card("Game Mode & Deep Focus Rules", None);
    mode_card.append(&make_toggle_row("Game Mode Active (`SUPER+ALT+G`)", "Disables blur, shadows, gaps, animations, and visualizers.", game_on, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.game_mode = on;
                let cfg = st.config.clone();
                apply_game_mode(on, &cfg, &mut st.saved_visual);
                st.sync_spectrum_lifecycle();
                set_power_profile(if on { "performance" } else { &cfg.power.power_profile });
            }
            notify_ui_refresh(&st_c);
        }
    }));
    mode_card.append(&make_toggle_row("Deep Focus Mode Active (`SUPER+ALT+M`)", "Auto-hides dock and reduces distractions.", focus_on, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.focus_mode = on;
                if on && st.config.power.focus_mode_grayscale {
                    let _ = apply_screen_shader("grayscale");
                } else {
                    let sh = st.config.shaders.active.clone();
                    let _ = apply_screen_shader(&sh);
                }
            }
            notify_ui_refresh(&st_c);
        }
    }));
    mode_card.append(&make_toggle_row("Focus Mode Grayscale Shader", "Engage monochrome GLSL grading automatically during Focus Mode.", pc.focus_mode_grayscale, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.power.focus_mode_grayscale = on;
            let _ = st.config.save();
        }
    }));
    root.append(&mode_card);

    // Config Snapshots & 1-Click Rollback
    let snap_card = make_section_card("Snapshots & 1-Click Rollback", None);
    let create_snap = Button::with_label("Export Config Snapshot Now");
    create_snap.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        create_snap.connect_clicked(move |b| {
            if let Ok(path) = st_c.borrow().config.export_snapshot(Some("manual")) {
                b.set_label(&format!(
                    "Saved {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
        });
    }
    snap_card.append(&create_snap);

    for snap in AetherConfig::list_snapshots().into_iter().take(5) {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let name = snap
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let lbl = Label::new(Some(&name));
        lbl.set_hexpand(true);
        lbl.set_halign(Align::Start);
        lbl.add_css_class("aether-mono");
        let restore = Button::with_label("Rollback");
        restore.add_css_class("aether-btn");
        let st_c = Rc::clone(&state);
        let p = snap.clone();
        restore.connect_clicked(move |b| {
            if let Ok(restored) = AetherConfig::restore_snapshot(&p) {
                {
                    let mut st = st_c.borrow_mut();
                    st.config = restored;
                    st.save_and_apply(true, true);
                }
                notify_ui_refresh(&st_c);
                b.set_label("Restored");
            }
        });
        row.append(&lbl);
        row.append(&restore);
        snap_card.append(&row);
    }
    root.append(&snap_card);

    // GitHub Dotfiles Status & Pure GitHub One-Command Installer
    let git_card = make_section_card("GitHub Dotfiles (`~/aether-dots`)", None);
    let (branch, modified) = dotfiles_git_status();
    let status_lbl = Label::new(Some(&format!(
        "Branch: {branch}   |   Modified files: {}",
        modified.len()
    )));
    status_lbl.set_halign(Align::Start);
    status_lbl.add_css_class("aether-mono");
    git_card.append(&status_lbl);

    if !modified.is_empty() {
        let list_txt = modified.iter().take(6).cloned().collect::<Vec<_>>().join("\n");
        let ml = Label::new(Some(&list_txt));
        ml.set_halign(Align::Start);
        ml.add_css_class("aether-mono");
        ml.add_css_class("aether-muted");
        git_card.append(&ml);
    }

    let install_cmd =
        "curl -fsSL https://raw.githubusercontent.com/axm-ezonar/aether-dots/main/install.sh | bash";
    let install_lbl = Label::new(Some(install_cmd));
    install_lbl.set_halign(Align::Start);
    install_lbl.set_selectable(true);
    install_lbl.add_css_class("aether-mono");
    git_card.append(&install_lbl);

    let copy_row = GtkBox::new(Orientation::Horizontal, 8);
    let copy_install = Button::with_label("Copy 1-Command GitHub Install");
    copy_install.add_css_class("aether-btn-accent");
    copy_install.connect_clicked(move |b| {
        copy_text(install_cmd);
        b.set_label("Copied Installer Command");
    });

    let copy_push = Button::with_label("Copy Git Push Command");
    copy_push.add_css_class("aether-btn");
    copy_push.connect_clicked(|b| {
        copy_text("cd ~/aether-dots && git add -A && git commit -m \"chore: sync dotfiles\" && git push origin main");
        b.set_label("Copied Git Command");
    });
    copy_row.append(&copy_install);
    copy_row.append(&copy_push);
    git_card.append(&copy_row);
    root.append(&git_card);

    root
}
