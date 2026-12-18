use aether_core::audio::{
    apply_eq_preset, set_app_volume, set_balance_and_mono, set_default_sink, set_default_source,
    set_output_volume,
};
use aether_core::dbus::{
    connect_wifi, set_bluetooth_powered, set_wifi_enabled, toggle_bluetooth_device,
};
use aether_core::hyprland::{apply_game_mode, apply_screen_shader, exec_cmd};
use aether_core::spawn_bg;
use aether_core::system::{
    clear_clipboard, copy_clip_entry, delete_clip_entry, list_clipboard, list_processes,
    set_brightness_percent, set_night_light, set_power_profile, terminate_process,
    toggle_recording,
};
use aether_ui::widgets::{draw_audio_spectrum, draw_sparkline, make_section_card, make_slider_row};
use chrono::Local;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Calendar, DrawingArea, Entry, Label, Orientation, Picture,
    PolicyType, ScrolledWindow,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::state::{DropdownKind, SettingsOpener, SharedState, notify_ui_refresh};

#[derive(Default)]
pub struct DropdownController {
    spectrum_area: Option<DrawingArea>,
    telemetry_areas: Vec<DrawingArea>,
}

impl DropdownController {
    pub fn queue_spectrum_draw(&self) {
        if let Some(ref area) = self.spectrum_area {
            area.queue_draw();
        }
    }

    pub fn queue_telemetry_draw(&self) {
        for area in &self.telemetry_areas {
            area.queue_draw();
        }
    }
}

pub fn build_dropdown_content(
    kind: DropdownKind,
    state: SharedState,
    close_cb: Rc<dyn Fn()>,
    open_settings: SettingsOpener,
    controller: Rc<RefCell<DropdownController>>,
) -> GtkBox {
    {
        let mut ctrl = controller.borrow_mut();
        ctrl.spectrum_area = None;
        ctrl.telemetry_areas.clear();
    }

    let root = GtkBox::new(Orientation::Vertical, 12);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);
    root.set_hexpand(true);
    root.set_vexpand(true);

    match kind {
        DropdownKind::Dashboard => build_dashboard(&root, state, close_cb, open_settings, controller),
        DropdownKind::ControlCenter => build_control_center(&root, state, close_cb, open_settings),
        DropdownKind::Calendar => build_calendar(&root, state),
        DropdownKind::Notifications => build_notifications(&root, state),
        DropdownKind::AudioMixer => build_audio_mixer(&root, state),
        DropdownKind::Clipboard => build_clipboard(&root, close_cb),
        DropdownKind::ProcessMonitor => build_process_monitor(&root),
        DropdownKind::IslandDeck => build_island_deck(&root, state, controller),
        DropdownKind::None => {}
    }

    root
}

fn build_dashboard(
    root: &GtkBox,
    state: SharedState,
    close_cb: Rc<dyn Fn()>,
    open_settings: SettingsOpener,
    controller: Rc<RefCell<DropdownController>>,
) {
    // Symmetric header with title + date subtitle on left and Settings Studio action on right
    let header = GtkBox::new(Orientation::Horizontal, 12);
    let title_col = GtkBox::new(Orientation::Vertical, 2);
    title_col.set_hexpand(true);
    let title = Label::new(Some("Dashboard"));
    title.add_css_class("aether-title");
    title.set_halign(Align::Start);
    let date_sub = Label::new(Some(&Local::now().format("%A, %d %B %Y").to_string()));
    date_sub.add_css_class("aether-muted");
    date_sub.set_halign(Align::Start);
    title_col.append(&title);
    title_col.append(&date_sub);

    let settings_btn = Button::with_label("Settings Studio");
    settings_btn.add_css_class("aether-btn");
    settings_btn.set_valign(Align::Center);
    {
        let close_c = Rc::clone(&close_cb);
        let open_s = Rc::clone(&open_settings);
        settings_btn.connect_clicked(move |_| {
            close_c();
            if let Some(ref cb) = *open_s.borrow() {
                cb(None);
            }
        });
    }
    header.append(&title_col);
    header.append(&settings_btn);
    root.append(&header);

    // Balanced 2-column symmetric grid filling 100% height cleanly
    let cols = GtkBox::new(Orientation::Horizontal, 12);
    cols.set_homogeneous(true);
    cols.set_vexpand(true);

    let left = GtkBox::new(Orientation::Vertical, 12);
    left.set_vexpand(true);

    // Left Card 1: Media & Live Spectrum
    if state.borrow().config.dashboard.show_media {
        let card = make_section_card("Media & Visualizer", None);
        let (track, artist, status) = state
            .borrow()
            .media
            .as_ref()
            .map(|m| (m.title.clone(), m.artist.clone(), m.status.clone()))
            .unwrap_or_else(|| {
                (
                    "No Active Media".to_string(),
                    "MPRIS standby".to_string(),
                    "Idle".to_string(),
                )
            });

        let trk_row = GtkBox::new(Orientation::Horizontal, 8);
        let trk_lbl = Label::new(Some(&track));
        trk_lbl.set_halign(Align::Start);
        trk_lbl.set_hexpand(true);
        trk_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        let status_badge = Label::new(Some(&status));
        status_badge.add_css_class("aether-badge");
        trk_row.append(&trk_lbl);
        trk_row.append(&status_badge);
        card.append(&trk_row);

        let art_lbl = Label::new(Some(&artist));
        art_lbl.set_halign(Align::Start);
        art_lbl.add_css_class("aether-muted");
        art_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        card.append(&art_lbl);

        let spec = DrawingArea::new();
        spec.set_content_height(46);
        spec.set_hexpand(true);
        {
            let st_s = Rc::clone(&state);
            spec.set_draw_func(move |_, cr, w, h| {
                let st = st_s.borrow();
                let bars = st.spectrum.snapshot();
                draw_audio_spectrum(
                    cr,
                    f64::from(w),
                    f64::from(h),
                    &bars,
                    &st.config.island.spectrum_style,
                    &st.palette,
                );
            });
        }
        controller.borrow_mut().spectrum_area = Some(spec.clone());
        card.append(&spec);

        let controls = GtkBox::new(Orientation::Horizontal, 8);
        controls.set_homogeneous(true);
        for (lbl, arg) in [("Previous", "previous"), ("Play / Pause", "play-pause"), ("Next", "next")] {
            let b = Button::with_label(lbl);
            b.add_css_class("aether-btn");
            let cmd_arg = arg.to_string();
            b.connect_clicked(move |_| {
                let a = cmd_arg.clone();
                spawn_bg(move || {
                    let _ = std::process::Command::new("playerctl").arg(&a).status();
                });
            });
            controls.append(&b);
        }
        card.append(&controls);
        left.append(&card);
    }

    // Left Card 2: System Telemetry (3 labeled sparkline tiles + clean battery footer, fills remaining height)
    if state.borrow().config.dashboard.show_telemetry {
        let card = make_section_card("System Telemetry", None);
        card.set_vexpand(true);

        let (cpu_p, ram_p, temp_c, bat_p, bat_w, bat_h) = {
            let st = state.borrow();
            (
                st.telemetry.cpu_percent,
                st.telemetry.ram_percent,
                st.telemetry.temp_c,
                st.battery.percent,
                st.battery.power_watts,
                st.battery.health_percent,
            )
        };

        let spark_row = GtkBox::new(Orientation::Horizontal, 8);
        spark_row.set_homogeneous(true);
        spark_row.set_vexpand(true);

        let specs = [
            (0usize, "CPU", format!("{cpu_p:.0}%")),
            (1usize, "RAM", format!("{ram_p:.0}%")),
            (2usize, "TEMP", format!("{temp_c:.0}°C")),
        ];
        for (idx, metric, val_text) in specs {
            let tile = GtkBox::new(Orientation::Vertical, 4);
            tile.set_vexpand(true);

            let top = GtkBox::new(Orientation::Horizontal, 4);
            let m_lbl = Label::new(Some(metric));
            m_lbl.add_css_class("aether-muted");
            m_lbl.set_halign(Align::Start);
            m_lbl.set_hexpand(true);
            let v_lbl = Label::new(Some(&val_text));
            v_lbl.add_css_class("aether-mono");
            v_lbl.add_css_class("aether-secondary");
            top.append(&m_lbl);
            top.append(&v_lbl);
            tile.append(&top);

            let area = DrawingArea::new();
            area.set_content_height(64);
            area.set_vexpand(true);
            let st_s = Rc::clone(&state);
            area.set_draw_func(move |_, cr, w, h| {
                let st = st_s.borrow();
                let (data, accent) = match idx {
                    0 => (st.cpu_history.iter().copied().collect::<Vec<_>>(), st.palette.primary),
                    1 => (st.ram_history.iter().copied().collect::<Vec<_>>(), st.palette.secondary),
                    _ => (st.temp_history.iter().copied().collect::<Vec<_>>(), st.palette.warning),
                };
                draw_sparkline(cr, f64::from(w), f64::from(h), &data, accent, &st.palette);
            });
            controller.borrow_mut().telemetry_areas.push(area.clone());
            tile.append(&area);
            spark_row.append(&tile);
        }
        card.append(&spark_row);

        let bat_foot = Label::new(Some(&format!(
            "Battery {:.0}%   ·   {:.1}W   ·   Health {:.0}%",
            bat_p, bat_w, bat_h
        )));
        bat_foot.set_halign(Align::Start);
        bat_foot.add_css_class("aether-mono");
        bat_foot.add_css_class("aether-muted");
        card.append(&bat_foot);

        left.append(&card);
    }

    // Right column: Weather + Quick Profiles + Quick Agenda (balanced height)
    let right = GtkBox::new(Orientation::Vertical, 12);
    right.set_vexpand(true);

    if state.borrow().config.dashboard.show_weather {
        let card = make_section_card("Weather", None);
        if let Some(ref wx) = state.borrow().weather {
            let unit = if state.borrow().config.dashboard.weather_units == "fahrenheit" {
                "F"
            } else {
                "C"
            };
            let hero_row = GtkBox::new(Orientation::Horizontal, 12);
            let temp_lbl = Label::new(Some(&format!("{:.0}°{unit}", wx.temp)));
            temp_lbl.add_css_class("aether-hero");
            temp_lbl.add_css_class("aether-tnum");
            let meta_col = GtkBox::new(Orientation::Vertical, 2);
            meta_col.set_valign(Align::Center);
            let loc_lbl = Label::new(Some(&format!("{}  ·  {}", wx.location, wx.condition)));
            loc_lbl.set_halign(Align::Start);
            let wind_lbl = Label::new(Some(&format!(
                "Feels like {:.0}°{unit}  ·  Wind {:.0} km/h",
                wx.apparent, wx.wind_kph
            )));
            wind_lbl.set_halign(Align::Start);
            wind_lbl.add_css_class("aether-muted");
            meta_col.append(&loc_lbl);
            meta_col.append(&wind_lbl);
            hero_row.append(&temp_lbl);
            hero_row.append(&meta_col);
            card.append(&hero_row);

            let days = GtkBox::new(Orientation::Horizontal, 6);
            days.set_homogeneous(true);
            for d in wx.forecast.iter().take(5) {
                let col = GtkBox::new(Orientation::Vertical, 2);
                col.set_halign(Align::Center);
                let day_lbl = Label::new(Some(d.date.get(5..).unwrap_or(&d.date)));
                day_lbl.add_css_class("aether-muted");
                let hi_lo = Label::new(Some(&format!("{:.0}/{:.0}°", d.temp_max, d.temp_min)));
                hi_lo.add_css_class("aether-mono");
                hi_lo.add_css_class("aether-secondary");
                col.append(&day_lbl);
                col.append(&hi_lo);
                days.append(&col);
            }
            card.append(&days);
        } else {
            let lbl = Label::new(Some("Syncing local forecast..."));
            lbl.set_halign(Align::Start);
            lbl.add_css_class("aether-muted");
            card.append(&lbl);
        }
        right.append(&card);
    }

    let profile_card = make_section_card("Quick Surface Style", None);
    let prof_row = GtkBox::new(Orientation::Horizontal, 8);
    prof_row.set_homogeneous(true);
    let active_style = state.borrow().config.theme.style.clone();
    for (label, style) in [
        ("Liquid Glass", "liquid-glass"),
        ("Frosted", "frosted-crystal"),
        ("OLED", "oled-contrast"),
    ] {
        let b = Button::with_label(label);
        b.add_css_class(if active_style == style {
            "aether-btn-accent"
        } else {
            "aether-btn"
        });
        let st_p = Rc::clone(&state);
        let style_s = style.to_string();
        b.connect_clicked(move |_| {
            {
                let mut st = st_p.borrow_mut();
                st.config.theme.style = style_s.clone();
                st.save_and_apply(false, false);
            }
            notify_ui_refresh(&st_p);
        });
        prof_row.append(&b);
    }
    profile_card.append(&prof_row);
    right.append(&profile_card);

    if state.borrow().config.dashboard.show_todo {
        let todo_card = make_section_card("Agenda", None);
        todo_card.set_vexpand(true);
        let todos = state.borrow().config.dashboard.todos.clone();
        for (idx, item) in todos.iter().enumerate() {
            let chk = gtk4::CheckButton::with_label(&item.text);
            chk.set_active(item.done);
            let st_t = Rc::clone(&state);
            chk.connect_toggled(move |c| {
                let mut st = st_t.borrow_mut();
                if let Some(t) = st.config.dashboard.todos.get_mut(idx) {
                    t.done = c.is_active();
                    let _ = st.config.save();
                }
            });
            todo_card.append(&chk);
        }
        right.append(&todo_card);
    }

    cols.append(&left);
    cols.append(&right);
    root.append(&cols);
}

fn build_control_center(
    root: &GtkBox,
    state: SharedState,
    close_cb: Rc<dyn Fn()>,
    open_settings: SettingsOpener,
) {
    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_vexpand(true);
    let inner = GtkBox::new(Orientation::Vertical, 10);

    let (wifi_on, bt_on, dnd_on, caff_on, night_on, game_on) = {
        let st = state.borrow();
        (
            st.network.wifi_enabled,
            st.bluetooth.powered,
            st.config.control_center.dnd_enabled,
            st.config.control_center.caffeine_enabled,
            st.config.control_center.night_light_enabled,
            st.game_mode,
        )
    };

    // Row 1: Wi-Fi | Bluetooth | DND (3 symmetric equal tiles)
    let row1 = GtkBox::new(Orientation::Horizontal, 8);
    row1.set_homogeneous(true);

    let wifi_btn = Button::with_label(if wifi_on { "Wi-Fi: On" } else { "Wi-Fi: Off" });
    wifi_btn.add_css_class(if wifi_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        wifi_btn.connect_clicked(move |b| {
            let next = !st_c.borrow().network.wifi_enabled;
            st_c.borrow_mut().network.wifi_enabled = next;
            b.set_label(if next { "Wi-Fi: On" } else { "Wi-Fi: Off" });
            spawn_bg(move || set_wifi_enabled(next));
            notify_ui_refresh(&st_c);
        });
    }

    let bt_btn = Button::with_label(if bt_on { "BT: On" } else { "BT: Off" });
    bt_btn.add_css_class(if bt_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        bt_btn.connect_clicked(move |b| {
            let next = !st_c.borrow().bluetooth.powered;
            st_c.borrow_mut().bluetooth.powered = next;
            b.set_label(if next { "BT: On" } else { "BT: Off" });
            spawn_bg(move || set_bluetooth_powered(next));
            notify_ui_refresh(&st_c);
        });
    }

    let dnd_btn = Button::with_label(if dnd_on { "DND: On" } else { "DND: Off" });
    dnd_btn.add_css_class(if dnd_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        dnd_btn.connect_clicked(move |b| {
            let next = {
                let mut st = st_c.borrow_mut();
                st.config.control_center.dnd_enabled = !st.config.control_center.dnd_enabled;
                let _ = st.config.save();
                st.config.control_center.dnd_enabled
            };
            b.set_label(if next { "DND: On" } else { "DND: Off" });
            notify_ui_refresh(&st_c);
        });
    }
    row1.append(&wifi_btn);
    row1.append(&bt_btn);
    row1.append(&dnd_btn);
    inner.append(&row1);

    // Row 2: Night Light | Caffeine | Game Mode (3 symmetric equal tiles)
    let row2 = GtkBox::new(Orientation::Horizontal, 8);
    row2.set_homogeneous(true);

    let night_btn = Button::with_label(if night_on { "Night: On" } else { "Night Light" });
    night_btn.add_css_class(if night_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        night_btn.connect_clicked(move |b| {
            let (next, temp) = {
                let mut st = st_c.borrow_mut();
                st.config.control_center.night_light_enabled =
                    !st.config.control_center.night_light_enabled;
                let _ = st.config.save();
                (
                    st.config.control_center.night_light_enabled,
                    st.config.control_center.night_light_temp,
                )
            };
            b.set_label(if next { "Night: On" } else { "Night Light" });
            spawn_bg(move || set_night_light(next, temp));
        });
    }

    let caff_btn = Button::with_label(if caff_on { "Caffeine: On" } else { "Caffeine" });
    caff_btn.add_css_class(if caff_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        caff_btn.connect_clicked(move |b| {
            let next = {
                let mut st = st_c.borrow_mut();
                st.config.control_center.caffeine_enabled =
                    !st.config.control_center.caffeine_enabled;
                let _ = st.config.save();
                st.config.control_center.caffeine_enabled
            };
            b.set_label(if next { "Caffeine: On" } else { "Caffeine" });
        });
    }

    let game_btn = Button::with_label(if game_on { "Game: On" } else { "Game Mode" });
    game_btn.add_css_class(if game_on { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        game_btn.connect_clicked(move |b| {
            let (next, cfg, saved_copy) = {
                let mut st = st_c.borrow_mut();
                st.game_mode = !st.game_mode;
                st.sync_spectrum_lifecycle();
                (st.game_mode, st.config.clone(), st.saved_visual.clone())
            };
            b.set_label(if next { "Game: On" } else { "Game Mode" });
            spawn_bg(move || {
                let mut tmp = saved_copy;
                apply_game_mode(next, &cfg, &mut tmp);
                set_power_profile(if next { "performance" } else { &cfg.power.power_profile });
            });
            notify_ui_refresh(&st_c);
        });
    }
    row2.append(&night_btn);
    row2.append(&caff_btn);
    row2.append(&game_btn);
    inner.append(&row2);

    // Display & Sound sliders (all system calls dispatched off-thread!)
    let sliders_card = make_section_card("Display & Sound", None);
    let cur_bright = state.borrow().telemetry.brightness_percent;
    let cur_vol = state.borrow().audio.output_volume;
    let cur_temp = f64::from(state.borrow().config.control_center.night_light_temp);

    sliders_card.append(&make_slider_row("Brightness", 5.0, 100.0, 1.0, cur_bright, "%", {
        let st_s = Rc::clone(&state);
        move |v| {
            st_s.borrow_mut().telemetry.brightness_percent = v;
            spawn_bg(move || {
                let _ = set_brightness_percent(v);
            });
        }
    }));
    sliders_card.append(&make_slider_row("Output Volume", 0.0, 120.0, 1.0, cur_vol, "%", {
        let st_s = Rc::clone(&state);
        move |v| {
            st_s.borrow_mut().audio.output_volume = v;
            spawn_bg(move || set_output_volume(v));
        }
    }));
    sliders_card.append(&make_slider_row("Night Light", 2400.0, 6500.0, 100.0, cur_temp, "K", {
        let st_s = Rc::clone(&state);
        move |v| {
            let t = v.round() as i32;
            let active = {
                let mut st = st_s.borrow_mut();
                st.config.control_center.night_light_temp = t;
                let _ = st.config.save();
                st.config.control_center.night_light_enabled
            };
            if active {
                spawn_bg(move || set_night_light(true, t));
            }
        }
    }));
    inner.append(&sliders_card);

    // Power Profile + Screen Shader
    let sys_card = make_section_card("Power & Screen Shader", None);
    let pp_row = GtkBox::new(Orientation::Horizontal, 6);
    pp_row.set_homogeneous(true);
    let cur_pp = state.borrow().config.power.power_profile.clone();
    for (lbl, id) in [
        ("Power Saver", "power-saver"),
        ("Balanced", "balanced"),
        ("Performance", "performance"),
    ] {
        let b = Button::with_label(lbl);
        b.add_css_class(if cur_pp == id { "aether-btn-accent" } else { "aether-btn" });
        let id_s = id.to_string();
        let st_p = Rc::clone(&state);
        b.connect_clicked(move |_| {
            let target = id_s.clone();
            {
                let mut st = st_p.borrow_mut();
                st.config.power.power_profile = target.clone();
                let _ = st.config.save();
            }
            spawn_bg(move || set_power_profile(&target));
        });
        pp_row.append(&b);
    }
    sys_card.append(&pp_row);

    let sh_row = GtkBox::new(Orientation::Horizontal, 6);
    sh_row.set_homogeneous(true);
    let cur_sh = state.borrow().config.shaders.active.clone();
    for (lbl, id) in [
        ("Normal", "normal"),
        ("Vibrance", "vibrance"),
        ("Warm", "warm"),
        ("Grayscale", "grayscale"),
    ] {
        let b = Button::with_label(lbl);
        b.add_css_class(if cur_sh == id { "aether-btn-accent" } else { "aether-btn" });
        let id_s = id.to_string();
        let st_p = Rc::clone(&state);
        b.connect_clicked(move |_| {
            let target = id_s.clone();
            {
                let mut st = st_p.borrow_mut();
                st.config.shaders.active = target.clone();
                let _ = st.config.save();
            }
            spawn_bg(move || {
                let _ = apply_screen_shader(&target);
            });
        });
        sh_row.append(&b);
    }
    sys_card.append(&sh_row);
    inner.append(&sys_card);

    // Cached Wi-Fi list (zero blocking on open!)
    let nets = state.borrow().network.networks.clone();
    if !nets.is_empty() {
        let wifi_card = make_section_card("Wi-Fi Networks", None);
        for net in nets.iter().take(4) {
            let row = GtkBox::new(Orientation::Horizontal, 8);
            let lbl = Label::new(Some(&format!(
                "{}  ({}%){}",
                net.ssid,
                net.signal,
                if net.active { "  [Active]" } else { "" }
            )));
            lbl.set_halign(Align::Start);
            lbl.set_hexpand(true);
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            let b = Button::with_label(if net.active { "Connected" } else { "Connect" });
            b.add_css_class(if net.active { "aether-btn-accent" } else { "aether-btn" });
            let ssid = net.ssid.clone();
            b.connect_clicked(move |_| {
                let s = ssid.clone();
                spawn_bg(move || connect_wifi(&s));
            });
            row.append(&lbl);
            row.append(&b);
            wifi_card.append(&row);
        }
        inner.append(&wifi_card);
    }

    // Cached Bluetooth devices
    let bt_devs = state.borrow().bluetooth.devices.clone();
    if !bt_devs.is_empty() {
        let bt_card = make_section_card("Bluetooth", None);
        for dev in bt_devs.iter().take(4) {
            let row = GtkBox::new(Orientation::Horizontal, 8);
            let lbl = Label::new(Some(&dev.name));
            lbl.set_halign(Align::Start);
            lbl.set_hexpand(true);
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            let b = Button::with_label(if dev.connected { "Disconnect" } else { "Connect" });
            b.add_css_class(if dev.connected { "aether-btn-accent" } else { "aether-btn" });
            let mac = dev.mac.clone();
            let conn = dev.connected;
            b.connect_clicked(move |_| {
                let m = mac.clone();
                spawn_bg(move || toggle_bluetooth_device(&m, conn));
            });
            row.append(&lbl);
            row.append(&b);
            bt_card.append(&row);
        }
        inner.append(&bt_card);
    }

    let actions_row = GtkBox::new(Orientation::Horizontal, 8);
    actions_row.set_homogeneous(true);
    for qa in state.borrow().config.control_center.custom_actions.clone() {
        let b = Button::with_label(&qa.label);
        b.add_css_class("aether-btn");
        let cmd = qa.command.clone();
        let close_c = Rc::clone(&close_cb);
        b.connect_clicked(move |_| {
            close_c();
            let c = cmd.clone();
            spawn_bg(move || {
                let _ = exec_cmd(&c);
            });
        });
        actions_row.append(&b);
    }
    let open_btn = Button::with_label("Settings");
    open_btn.add_css_class("aether-btn-accent");
    {
        let close_c = Rc::clone(&close_cb);
        let open_s = Rc::clone(&open_settings);
        open_btn.connect_clicked(move |_| {
            close_c();
            if let Some(ref cb) = *open_s.borrow() {
                cb(None);
            }
        });
    }
    actions_row.append(&open_btn);
    inner.append(&actions_row);

    scroller.set_child(Some(&inner));
    root.append(&scroller);
}

fn build_calendar(root: &GtkBox, state: SharedState) {
    let title = Label::new(Some("Calendar & Agenda"));
    title.add_css_class("aether-title");
    title.set_halign(Align::Start);
    root.append(&title);

    let cal = Calendar::new();
    root.append(&cal);

    let todo_card = make_section_card("Today's Tasks", None);
    for (idx, item) in state.borrow().config.dashboard.todos.iter().enumerate() {
        let chk = gtk4::CheckButton::with_label(&item.text);
        chk.set_active(item.done);
        let st_c = Rc::clone(&state);
        chk.connect_toggled(move |c| {
            let mut st = st_c.borrow_mut();
            if let Some(t) = st.config.dashboard.todos.get_mut(idx) {
                t.done = c.is_active();
                let _ = st.config.save();
            }
        });
        todo_card.append(&chk);
    }
    root.append(&todo_card);
}

fn build_notifications(root: &GtkBox, state: SharedState) {
    let head = GtkBox::new(Orientation::Horizontal, 8);
    let title = Label::new(Some("Notifications"));
    title.add_css_class("aether-title");
    title.set_hexpand(true);
    title.set_halign(Align::Start);

    let clear_btn = Button::with_label("Clear All");
    clear_btn.add_css_class("aether-btn");
    {
        let st_c = Rc::clone(&state);
        let root_c = root.clone();
        clear_btn.connect_clicked(move |_| {
            st_c.borrow_mut().notifications.clear();
            notify_ui_refresh(&st_c);
            while let Some(child) = root_c.last_child() {
                if root_c.first_child() == Some(child.clone()) {
                    break;
                }
                root_c.remove(&child);
            }
            let empty = Label::new(Some("All caught up."));
            empty.add_css_class("aether-muted");
            root_c.append(&empty);
        });
    }
    head.append(&title);
    head.append(&clear_btn);
    root.append(&head);

    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_vexpand(true);
    let list = GtkBox::new(Orientation::Vertical, 8);
    let items = state.borrow().notifications.clone();
    if items.is_empty() {
        let empty = Label::new(Some("No recent notifications."));
        empty.add_css_class("aether-muted");
        empty.set_margin_top(24);
        list.append(&empty);
    } else {
        for n in items.iter().rev() {
            let card = make_section_card(&n.summary, Some(&format!("{}  ·  {}", n.app_name, n.timestamp)));
            if !n.body.is_empty() {
                let body = Label::new(Some(&n.body));
                body.set_halign(Align::Start);
                body.set_wrap(true);
                card.append(&body);
            }
            list.append(&card);
        }
    }
    scroller.set_child(Some(&list));
    root.append(&scroller);
}

fn build_audio_mixer(root: &GtkBox, state: SharedState) {
    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_vexpand(true);
    let inner = GtkBox::new(Orientation::Vertical, 10);

    let st = state.borrow();
    let master_card = make_section_card("PipeWire Master & EQ", None);
    let vol = st.audio.output_volume;
    let bal = st.config.audio.balance;
    let mono = st.config.audio.mono;
    let eq = st.config.audio.eq_preset.clone();
    let sinks = st.audio.sinks.clone();
    let sources = st.audio.sources.clone();
    let streams = st.audio.streams.clone();
    drop(st);

    master_card.append(&make_slider_row("Master Output", 0.0, 120.0, 1.0, vol, "%", {
        let st_c = Rc::clone(&state);
        move |v| {
            st_c.borrow_mut().audio.output_volume = v;
            spawn_bg(move || set_output_volume(v));
        }
    }));

    master_card.append(&make_slider_row("L / R Balance", -1.0, 1.0, 0.05, bal, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let (cur_v, cur_m) = {
                let mut st = st_c.borrow_mut();
                st.config.audio.balance = v;
                let _ = st.config.save();
                (st.audio.output_volume, st.config.audio.mono)
            };
            spawn_bg(move || set_balance_and_mono(cur_v, v, cur_m));
        }
    }));

    let eq_row = GtkBox::new(Orientation::Horizontal, 4);
    eq_row.set_homogeneous(true);
    for preset in ["flat", "bass", "vocal", "clarity", "studio", "night"] {
        let b = Button::with_label(preset);
        b.add_css_class(if eq == preset { "aether-btn-accent" } else { "aether-btn" });
        let p_s = preset.to_string();
        let st_c = Rc::clone(&state);
        b.connect_clicked(move |_| {
            let p_bg = p_s.clone();
            {
                let mut st = st_c.borrow_mut();
                st.config.audio.eq_preset = p_s.clone();
                let _ = st.config.save();
            }
            spawn_bg(move || apply_eq_preset(&p_bg));
        });
        eq_row.append(&b);
    }
    master_card.append(&eq_row);

    let mono_btn = Button::with_label(if mono { "Mono: On" } else { "Mono: Off" });
    mono_btn.add_css_class(if mono { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_c = Rc::clone(&state);
        mono_btn.connect_clicked(move |b| {
            let (cur_v, cur_b, next_m) = {
                let mut st = st_c.borrow_mut();
                st.config.audio.mono = !st.config.audio.mono;
                let _ = st.config.save();
                (st.audio.output_volume, st.config.audio.balance, st.config.audio.mono)
            };
            b.set_label(if next_m { "Mono: On" } else { "Mono: Off" });
            spawn_bg(move || set_balance_and_mono(cur_v, cur_b, next_m));
        });
    }
    master_card.append(&mono_btn);
    inner.append(&master_card);

    if !streams.is_empty() {
        let app_card = make_section_card("Per-App Mixer", None);
        for s in streams {
            let idx = s.index;
            app_card.append(&make_slider_row(
                &s.app_name,
                0.0,
                150.0,
                2.0,
                f64::from(s.volume_percent),
                "%",
                move |v| {
                    let pct = v.round() as u32;
                    spawn_bg(move || set_app_volume(idx, pct));
                },
            ));
        }
        inner.append(&app_card);
    }

    if !sinks.is_empty() {
        let dev_card = make_section_card("Output Devices", None);
        for s in sinks {
            let b = Button::with_label(&s.description);
            b.add_css_class(if s.is_default { "aether-btn-accent" } else { "aether-btn" });
            let name = s.name.clone();
            b.connect_clicked(move |_| {
                let n = name.clone();
                spawn_bg(move || set_default_sink(&n));
            });
            dev_card.append(&b);
        }
        inner.append(&dev_card);
    }

    if !sources.is_empty() {
        let src_card = make_section_card("Input Microphones", None);
        for s in sources {
            let b = Button::with_label(&s.description);
            b.add_css_class(if s.is_default { "aether-btn-accent" } else { "aether-btn" });
            let name = s.name.clone();
            b.connect_clicked(move |_| {
                let n = name.clone();
                spawn_bg(move || set_default_source(&n));
            });
            src_card.append(&b);
        }
        inner.append(&src_card);
    }

    scroller.set_child(Some(&inner));
    root.append(&scroller);
}

fn build_clipboard(root: &GtkBox, close_cb: Rc<dyn Fn()>) {
    let head = GtkBox::new(Orientation::Horizontal, 8);
    let search = Entry::new();
    search.set_placeholder_text(Some("Filter clipboard history..."));
    search.set_hexpand(true);

    let clear_btn = Button::with_label("Clear All");
    clear_btn.add_css_class("aether-btn-danger");
    head.append(&search);
    head.append(&clear_btn);
    root.append(&head);

    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_vexpand(true);
    let list = GtkBox::new(Orientation::Vertical, 6);
    scroller.set_child(Some(&list));
    root.append(&scroller);

    let cached_entries = Rc::new(RefCell::new(list_clipboard(40)));
    let render: Rc<dyn Fn(String)> = {
        let list_c = list.clone();
        let close_c = Rc::clone(&close_cb);
        let cache_c = Rc::clone(&cached_entries);
        Rc::new(move |query: String| {
            while let Some(ch) = list_c.first_child() {
                list_c.remove(&ch);
            }
            let q = query.to_ascii_lowercase();
            let entries = cache_c.borrow();
            if entries.is_empty() {
                let lbl = Label::new(Some("Clipboard history is empty."));
                lbl.add_css_class("aether-muted");
                list_c.append(&lbl);
                return;
            }
            for item in entries.iter() {
                if !q.is_empty() && !item.preview.to_ascii_lowercase().contains(&q) {
                    continue;
                }
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.add_css_class("aether-card");

                if let Some(ref thumb) = item.image_thumb {
                    let pic = Picture::for_filename(thumb);
                    pic.set_size_request(56, 36);
                    row.append(&pic);
                }

                let btn = Button::new();
                btn.set_hexpand(true);
                btn.set_has_frame(false);
                let lbl = Label::new(Some(&item.preview));
                lbl.set_halign(Align::Start);
                lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                lbl.set_max_width_chars(46);
                btn.set_child(Some(&lbl));
                let raw_copy = item.raw_line.clone();
                let close_click = Rc::clone(&close_c);
                btn.connect_clicked(move |_| {
                    let r = raw_copy.clone();
                    spawn_bg(move || copy_clip_entry(&r));
                    close_click();
                });

                let del = Button::with_label("×");
                del.add_css_class("aether-btn");
                let raw_del = item.raw_line.clone();
                let row_del = row.clone();
                let list_del = list_c.clone();
                del.connect_clicked(move |_| {
                    let r = raw_del.clone();
                    spawn_bg(move || delete_clip_entry(&r));
                    list_del.remove(&row_del);
                });

                row.append(&btn);
                row.append(&del);
                list_c.append(&row);
            }
        })
    };

    render(String::new());
    {
        let ren = Rc::clone(&render);
        search.connect_changed(move |e| ren(e.text().to_string()));
    }
    {
        let ren = Rc::clone(&render);
        let cache_cl = Rc::clone(&cached_entries);
        clear_btn.connect_clicked(move |_| {
            cache_cl.borrow_mut().clear();
            spawn_bg(clear_clipboard);
            ren(String::new());
        });
    }
}

fn build_process_monitor(root: &GtkBox) {
    let sort_mem = Rc::new(RefCell::new(false));
    let head = GtkBox::new(Orientation::Horizontal, 8);
    let search = Entry::new();
    search.set_placeholder_text(Some("Filter processes (critical processes protected)..."));
    search.set_hexpand(true);

    let sort_btn = Button::with_label("Sort: CPU");
    sort_btn.add_css_class("aether-btn");
    head.append(&search);
    head.append(&sort_btn);
    root.append(&head);

    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_vexpand(true);
    let list = GtkBox::new(Orientation::Vertical, 6);
    scroller.set_child(Some(&list));
    root.append(&scroller);

    let populate: Rc<dyn Fn(String, bool)> = {
        let list_c = list.clone();
        Rc::new(move |query: String, by_mem: bool| {
            while let Some(ch) = list_c.first_child() {
                list_c.remove(&ch);
            }
            let q = query.to_ascii_lowercase();
            for proc_item in list_processes(32, by_mem) {
                if !q.is_empty() && !proc_item.name.to_ascii_lowercase().contains(&q) {
                    continue;
                }
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.add_css_class("aether-card");

                let name = Label::new(Some(&format!("{}  (PID {})", proc_item.name, proc_item.pid)));
                name.set_halign(Align::Start);
                name.set_hexpand(true);
                name.set_ellipsize(gtk4::pango::EllipsizeMode::End);

                let stats = Label::new(Some(&format!(
                    "{:5.1}%   {:6.0} MB",
                    proc_item.cpu_percent, proc_item.mem_mb
                )));
                stats.add_css_class("aether-mono");
                stats.add_css_class("aether-secondary");

                let kill_btn = Button::with_label("End");
                kill_btn.add_css_class("aether-btn-danger");
                let pid = proc_item.pid;
                let row_k = row.clone();
                let list_k = list_c.clone();
                kill_btn.connect_clicked(move |_| {
                    if terminate_process(pid).is_ok() {
                        list_k.remove(&row_k);
                    }
                });

                row.append(&name);
                row.append(&stats);
                row.append(&kill_btn);
                list_c.append(&row);
            }
        })
    };

    populate(String::new(), false);
    {
        let pop = Rc::clone(&populate);
        let sm = Rc::clone(&sort_mem);
        search.connect_changed(move |e| pop(e.text().to_string(), *sm.borrow()));
    }
    {
        let pop = Rc::clone(&populate);
        let sm = Rc::clone(&sort_mem);
        let s_entry = search.clone();
        sort_btn.connect_clicked(move |b| {
            let next = !*sm.borrow();
            *sm.borrow_mut() = next;
            b.set_label(if next { "Sort: RAM" } else { "Sort: CPU" });
            pop(s_entry.text().to_string(), next);
        });
    }
}

fn build_island_deck(
    root: &GtkBox,
    state: SharedState,
    controller: Rc<RefCell<DropdownController>>,
) {
    let st = state.borrow();
    let (title, artist, status, pos_us, len_us, lyric) = if let Some(ref m) = st.media {
        let lyr = st
            .lyrics
            .as_ref()
            .and_then(|l| l.line_at(m.position_us / 1000))
            .unwrap_or("")
            .to_string();
        (
            if m.title.is_empty() {
                "Media Idle".to_string()
            } else {
                m.title.clone()
            },
            m.artist.clone(),
            m.status.clone(),
            m.position_us,
            m.length_us.max(1),
            lyr,
        )
    } else {
        (
            "Dynamic Island".to_string(),
            "No active media player".to_string(),
            "Idle".to_string(),
            0,
            1,
            String::new(),
        )
    };
    let pomo_running = st.pomodoro_running;
    let pomo_sec = st.pomodoro_remaining_sec;
    let rec = st.recording;
    drop(st);

    let top_row = GtkBox::new(Orientation::Horizontal, 10);
    let info = GtkBox::new(Orientation::Vertical, 2);
    info.set_hexpand(true);
    let t_lbl = Label::new(Some(&title));
    t_lbl.set_halign(Align::Start);
    t_lbl.add_css_class("aether-title");
    t_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let a_lbl = Label::new(Some(&format!("{artist}  ·  {status}")));
    a_lbl.set_halign(Align::Start);
    a_lbl.add_css_class("aether-muted");
    info.append(&t_lbl);
    info.append(&a_lbl);
    if !lyric.is_empty() && state.borrow().config.island.show_lyrics {
        let l_lbl = Label::new(Some(&lyric));
        l_lbl.set_halign(Align::Start);
        l_lbl.add_css_class("aether-secondary");
        l_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        info.append(&l_lbl);
    }
    top_row.append(&info);

    let spec = DrawingArea::new();
    spec.set_content_width(132);
    spec.set_content_height(46);
    {
        let st_s = Rc::clone(&state);
        spec.set_draw_func(move |_, cr, w, h| {
            let st = st_s.borrow();
            let bars = st.spectrum.snapshot();
            draw_audio_spectrum(
                cr,
                f64::from(w),
                f64::from(h),
                &bars,
                &st.config.island.spectrum_style,
                &st.palette,
            );
        });
    }
    controller.borrow_mut().spectrum_area = Some(spec.clone());
    top_row.append(&spec);
    root.append(&top_row);

    let pct = (pos_us as f64 / len_us as f64 * 100.0).clamp(0.0, 100.0);
    let seek_scale = gtk4::Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    seek_scale.set_draw_value(false);
    seek_scale.set_value(pct);
    seek_scale.connect_value_changed(move |s| {
        if len_us > 1_000_000 {
            let sec = (s.value() / 100.0) * (len_us as f64 / 1_000_000.0);
            spawn_bg(move || {
                let _ = std::process::Command::new("playerctl")
                    .args(["position", &format!("{sec:.1}")])
                    .status();
            });
        }
    });
    root.append(&seek_scale);

    let row = GtkBox::new(Orientation::Horizontal, 6);
    row.set_homogeneous(true);
    for (lbl, cmd) in [("Prev", "previous"), ("Play/Pause", "play-pause"), ("Next", "next")] {
        let b = Button::with_label(lbl);
        b.add_css_class("aether-btn");
        let cmd_s = cmd.to_string();
        b.connect_clicked(move |_| {
            let c = cmd_s.clone();
            spawn_bg(move || {
                let _ = std::process::Command::new("playerctl").arg(&c).status();
            });
        });
        row.append(&b);
    }

    let pomo_btn = Button::with_label(&format!(
        "Focus {:02}:{:02}",
        pomo_sec / 60,
        pomo_sec % 60
    ));
    pomo_btn.add_css_class(if pomo_running { "aether-btn-accent" } else { "aether-btn" });
    {
        let st_p = Rc::clone(&state);
        pomo_btn.connect_clicked(move |_| {
            let mut st = st_p.borrow_mut();
            st.pomodoro_running = !st.pomodoro_running;
            if st.pomodoro_remaining_sec == 0 {
                st.pomodoro_remaining_sec = 25 * 60;
            }
            drop(st);
            notify_ui_refresh(&st_p);
        });
    }
    row.append(&pomo_btn);

    let rec_btn = Button::with_label(if rec { "Stop Rec" } else { "Record" });
    rec_btn.add_css_class(if rec { "aether-btn-danger" } else { "aether-btn" });
    {
        let st_r = Rc::clone(&state);
        rec_btn.connect_clicked(move |b| {
            let next = !st_r.borrow().recording;
            st_r.borrow_mut().recording = next;
            b.set_label(if next { "Stop Rec" } else { "Record" });
            spawn_bg(|| {
                let _ = toggle_recording(false);
            });
            notify_ui_refresh(&st_r);
        });
    }
    row.append(&rec_btn);
    root.append(&row);
}
