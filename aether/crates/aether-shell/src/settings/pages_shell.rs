use aether_core::config::QuickAction;
use aether_core::system::{apply_hypridle_config, fetch_weather, set_night_light};
use aether_ui::glass::rounded_rect_path;
use aether_ui::widgets::{
    make_dropdown_row, make_section_card, make_slider_row, make_toggle_row,
};
use chrono::Local;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, DrawingArea, Entry, Label, Orientation};
use std::rc::Rc;

use crate::state::{SharedState, notify_ui_refresh};

// Page 09: Top Bar Builder
pub fn page_topbar(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let bcfg = state.borrow().config.bar.clone();

    let geom_card = make_section_card("Bar Geometry & Style", None);
    geom_card.append(&make_dropdown_row(
        "Bar Style",
        &["floating", "docked", "split-islands"],
        &bcfg.style,
        {
            let st_c = Rc::clone(&state);
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.bar.style = val;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    geom_card.append(&make_slider_row("Bar Height", 28.0, 52.0, 2.0, f64::from(bcfg.height), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.bar.height = v.round() as i32;
                st.save_and_apply(false, false);
            }
            notify_ui_refresh(&st_c);
        }
    }));
    geom_card.append(&make_slider_row("Top Margin", 0.0, 20.0, 2.0, f64::from(bcfg.margin_top), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.bar.margin_top = v.round() as i32;
                st.save_and_apply(false, false);
            }
            notify_ui_refresh(&st_c);
        }
    }));
    geom_card.append(&make_slider_row(
        "Horizontal Margin",
        0.0,
        32.0,
        2.0,
        f64::from(bcfg.margin_horizontal),
        "px",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.bar.margin_horizontal = v.round() as i32;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&geom_card);

    // Interactive Module Reorder & Visibility Editor
    let mod_card = make_section_card(
        "Bar Module Order & Visibility",
        Some("Reorder modules within Left and Right zones or toggle visibility live."),
    );

    let build_zone = |title: &str, is_left: bool| -> GtkBox {
        let zbox = GtkBox::new(Orientation::Vertical, 6);
        let lbl = Label::new(Some(title));
        lbl.set_halign(Align::Start);
        lbl.add_css_class("aether-secondary");
        zbox.append(&lbl);

        let list = if is_left {
            state.borrow().config.bar.left_modules.clone()
        } else {
            state.borrow().config.bar.right_modules.clone()
        };
        let hidden = state.borrow().config.bar.hidden_modules.clone();

        for (idx, m) in list.iter().enumerate() {
            let row = GtkBox::new(Orientation::Horizontal, 6);
            let name = Label::new(Some(m));
            name.set_hexpand(true);
            name.set_halign(Align::Start);

            let up = Button::with_label("Up");
            up.add_css_class("aether-btn");
            let st_u = Rc::clone(&state);
            up.connect_clicked(move |_| {
                {
                    let mut st = st_u.borrow_mut();
                    let target = if is_left {
                        &mut st.config.bar.left_modules
                    } else {
                        &mut st.config.bar.right_modules
                    };
                    if idx > 0 && idx < target.len() {
                        target.swap(idx, idx - 1);
                        let _ = st.config.save();
                    }
                }
                notify_ui_refresh(&st_u);
            });

            let down = Button::with_label("Down");
            down.add_css_class("aether-btn");
            let st_d = Rc::clone(&state);
            down.connect_clicked(move |_| {
                {
                    let mut st = st_d.borrow_mut();
                    let target = if is_left {
                        &mut st.config.bar.left_modules
                    } else {
                        &mut st.config.bar.right_modules
                    };
                    if idx + 1 < target.len() {
                        target.swap(idx, idx + 1);
                        let _ = st.config.save();
                    }
                }
                notify_ui_refresh(&st_d);
            });

            let vis = gtk4::Switch::new();
            vis.set_active(!hidden.contains(m));
            vis.set_valign(Align::Center);
            let mod_name = m.clone();
            let st_v = Rc::clone(&state);
            vis.connect_state_set(move |_, show| {
                {
                    let mut st = st_v.borrow_mut();
                    if show {
                        st.config.bar.hidden_modules.retain(|x| x != &mod_name);
                    } else if !st.config.bar.hidden_modules.contains(&mod_name) {
                        st.config.bar.hidden_modules.push(mod_name.clone());
                    }
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_v);
                glib::Propagation::Proceed
            });

            row.append(&name);
            row.append(&up);
            row.append(&down);
            row.append(&vis);
            zbox.append(&row);
        }
        zbox
    };

    mod_card.append(&build_zone("Left Zone", true));
    mod_card.append(&build_zone("Right Zone", false));
    root.append(&mod_card);
    root
}

// Page 10: Dynamic Island Studio
pub fn page_island(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let icfg = state.borrow().config.island.clone();

    let card = make_section_card(
        "Dynamic Island Physics & Continuity",
        Some("Critically damped 60Hz VSync springs maintain continuous squircle geometry across states."),
    );
    card.append(&make_slider_row("Idle Width", 160.0, 380.0, 8.0, f64::from(icfg.idle_width), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.island.idle_width = v.round() as i32;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Idle Height", 24.0, 38.0, 2.0, f64::from(icfg.idle_height), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.island.idle_height = v.round() as i32;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Spring Stiffness", 120.0, 520.0, 10.0, icfg.spring_stiffness, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.island.spring_stiffness = v;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Spring Damping", 14.0, 60.0, 2.0, icfg.spring_damping, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.island.spring_damping = v;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Squircle Corner Radius", 8.0, 24.0, 1.0, f64::from(icfg.corner_radius), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.island.corner_radius = v.round() as i32;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_dropdown_row(
        "Audio Spectrum Visualizer Style",
        &["bars", "wave", "dots", "ring", "off"],
        &icfg.spectrum_style,
        {
            let st_c = Rc::clone(&state);
            move |val| {
                let mut st = st_c.borrow_mut();
                st.config.island.spectrum_style = val;
                let _ = st.config.save();
                st.sync_spectrum_lifecycle();
            }
        },
    ));
    card.append(&make_toggle_row("Hover Peek Expansion", "Gently widen capsule on pointer hover.", icfg.hover_peek, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.island.hover_peek = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Live Synced Lyrics Peek", "Display current lyric line via lrclib.net when playing music.", icfg.show_lyrics, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.island.show_lyrics = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Pomodoro Focus Timer Pill", "Show active countdown timer directly inside the Island.", icfg.show_pomodoro, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.island.show_pomodoro = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Live Recording Pulse Badge", "Display pulsing REC badge during wf-recorder capture.", icfg.show_recording, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.island.show_recording = on;
            let _ = st.config.save();
        }
    }));
    root.append(&card);
    root
}

// Page 11: Workspace Switcher Studio
pub fn page_workspaces(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let wcfg = state.borrow().config.workspaces.clone();

    let card = make_section_card(
        "Dynamic Workspace Switcher",
        Some("Renders only occupied workspaces plus the active workspace, with debounced r+1/r-1 infinite scrolling."),
    );
    card.append(&make_toggle_row(
        "Auto-Hide Empty Workspaces",
        "Collapse and remove empty workspace pills immediately upon scrolling away.",
        wcfg.hide_empty,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.workspaces.hide_empty = on;
                    st.hypr = aether_core::hyprland::query_snapshot(on);
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    card.append(&make_toggle_row(
        "Infinite Scroll Workspace Creation",
        "Scroll wheel over workspace pills steps via r+1 / r-1 cleanly.",
        wcfg.infinite_scroll,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.workspaces.infinite_scroll = on;
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    card.append(&make_slider_row(
        "Scroll Debounce",
        40.0,
        220.0,
        5.0,
        wcfg.scroll_debounce_ms as f64,
        "ms",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                let mut st = st_c.borrow_mut();
                st.config.workspaces.scroll_debounce_ms = v.round() as u64;
                let _ = st.config.save();
            }
        },
    ));
    card.append(&make_toggle_row(
        "Invert Workspace Scroll Direction",
        "Swap forward and backward workspace step direction.",
        wcfg.invert_scroll,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.workspaces.invert_scroll = on;
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    card.append(&make_dropdown_row(
        "Pill Geometry",
        &["number-icons", "capsule", "dot", "icons-only"],
        &wcfg.pill_geometry,
        {
            let st_c = Rc::clone(&state);
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.workspaces.pill_geometry = val;
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    card.append(&make_toggle_row(
        "Hover Window-List Peek",
        "Show live clickable window list under occupied workspace pills on hover.",
        wcfg.hover_window_peek,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.workspaces.hover_window_peek = on;
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&card);
    root
}

// Page 12: Dock Studio
pub fn page_dock(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let dcfg = state.borrow().config.dock.clone();

    let card = make_section_card("Floating Dock Configuration", None);
    card.append(&make_toggle_row("Enable Floating Dock", "Display pinned and running applications.", dcfg.enabled, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.dock.enabled = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_dropdown_row("Position", &["bottom", "left", "right"], &dcfg.position, {
        let st_c = Rc::clone(&state);
        move |val| {
            {
                let mut st = st_c.borrow_mut();
                st.config.dock.position = val;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_dropdown_row("Visibility Mode", &["smart-dodge", "always", "auto-hide"], &dcfg.visibility, {
        let st_c = Rc::clone(&state);
        move |val| {
            {
                let mut st = st_c.borrow_mut();
                st.config.dock.visibility = val;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Icon Size", 28.0, 64.0, 2.0, f64::from(dcfg.icon_size), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.dock.icon_size = v.round() as i32;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Hover Magnification", 1.0, 1.6, 0.05, dcfg.hover_magnification, "x", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.dock.hover_magnification = v;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Liquid Glass Backdrop", "Render frosted optical glass behind dock icons.", dcfg.glass_backdrop, {
        let st_c = Rc::clone(&state);
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.dock.glass_backdrop = on;
                let _ = st.config.save();
            }
            notify_ui_refresh(&st_c);
        }
    }));
    root.append(&card);

    // Pinned app manager
    let pin_card = make_section_card("Pinned Dock Applications", None);
    let add_row = GtkBox::new(Orientation::Horizontal, 8);
    let add_entry = Entry::new();
    add_entry.set_placeholder_text(Some("Add command/icon name (e.g. firefox, ghostty)..."));
    add_entry.set_hexpand(true);
    let add_btn = Button::with_label("Pin App");
    add_btn.add_css_class("aether-btn-accent");
    {
        let e = add_entry.clone();
        let st_c = Rc::clone(&state);
        add_btn.connect_clicked(move |_| {
            let val = e.text().trim().to_string();
            if !val.is_empty() {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.dock.pinned_apps.push(val);
                    let _ = st.config.save();
                }
                e.set_text("");
                notify_ui_refresh(&st_c);
            }
        });
    }
    add_row.append(&add_entry);
    add_row.append(&add_btn);
    pin_card.append(&add_row);

    for (idx, app) in dcfg.pinned_apps.iter().enumerate() {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let lbl = Label::new(Some(app));
        lbl.set_hexpand(true);
        lbl.set_halign(Align::Start);
        let rm = Button::with_label("Remove");
        rm.add_css_class("aether-btn-danger");
        let st_c = Rc::clone(&state);
        rm.connect_clicked(move |b| {
            {
                let mut st = st_c.borrow_mut();
                if idx < st.config.dock.pinned_apps.len() {
                    st.config.dock.pinned_apps.remove(idx);
                    let _ = st.config.save();
                }
            }
            b.set_sensitive(false);
            notify_ui_refresh(&st_c);
        });
        row.append(&lbl);
        row.append(&rm);
        pin_card.append(&row);
    }
    root.append(&pin_card);
    root
}

// Page 13: Unified Dashboard Studio
pub fn page_dashboard(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let dcfg = state.borrow().config.dashboard.clone();

    let card = make_section_card("Dashboard Drop-Down Modules", None);
    card.append(&make_toggle_row("Media Player & Live Spectrum", "Display MPRIS controls and live audio visualizer.", dcfg.show_media, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.dashboard.show_media = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("System Telemetry Sparklines", "Live CPU, RAM, Temperature, and Battery wattage graphs.", dcfg.show_telemetry, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.dashboard.show_telemetry = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Open-Meteo 5-Day Weather", "Fetch local temperature and 5-day forecast.", dcfg.show_weather, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.dashboard.show_weather = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Quick To-Do Agenda", "Interactive checklist saved inside config.toml.", dcfg.show_todo, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.dashboard.show_todo = on;
            let _ = st.config.save();
        }
    }));
    root.append(&card);

    let wx_card = make_section_card("Open-Meteo Weather Location", None);
    let row = GtkBox::new(Orientation::Horizontal, 8);
    let e_loc = Entry::builder().text(&dcfg.weather_location).placeholder_text("City").build();
    let e_lat = Entry::builder().text(format!("{:.4}", dcfg.weather_lat)).placeholder_text("Lat").build();
    let e_lon = Entry::builder().text(format!("{:.4}", dcfg.weather_lon)).placeholder_text("Lon").build();
    let save_wx = Button::with_label("Save & Refresh");
    save_wx.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        let el = e_loc.clone();
        let ela = e_lat.clone();
        let elo = e_lon.clone();
        save_wx.connect_clicked(move |b| {
            let loc = el.text().to_string();
            let lat = ela.text().parse::<f64>().unwrap_or(30.0444);
            let lon = elo.text().parse::<f64>().unwrap_or(31.2357);
            let units = {
                let mut st = st_c.borrow_mut();
                st.config.dashboard.weather_location = loc.clone();
                st.config.dashboard.weather_lat = lat;
                st.config.dashboard.weather_lon = lon;
                let _ = st.config.save();
                st.config.dashboard.weather_units.clone()
            };
            if let Ok(data) = fetch_weather(&loc, lat, lon, &units) {
                st_c.borrow_mut().weather = Some(data);
                b.set_label("Synced");
            }
        });
    }
    row.append(&e_loc);
    row.append(&e_lat);
    row.append(&e_lon);
    row.append(&save_wx);
    wx_card.append(&row);
    wx_card.append(&make_dropdown_row("Temperature Units", &["celsius", "fahrenheit"], &dcfg.weather_units, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.dashboard.weather_units = val;
            let _ = st.config.save();
        }
    }));
    root.append(&wx_card);
    root
}

// Page 14: Control Center Studio
pub fn page_control_center(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let cc = state.borrow().config.control_center.clone();

    let card = make_section_card("Control Center Tiles & Defaults", None);
    card.append(&make_toggle_row("Wi-Fi Inline Scanner", "Show live SSID scanner inside Control Center.", cc.show_wifi, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.control_center.show_wifi = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Bluetooth Device List", "Show paired Bluetooth connect toggles.", cc.show_bluetooth, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.control_center.show_bluetooth = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Night Light (hyprsunset)", "Enable warm gamma shift.", cc.night_light_enabled, {
        let st_c = Rc::clone(&state);
        move |on| {
            let temp = {
                let mut st = st_c.borrow_mut();
                st.config.control_center.night_light_enabled = on;
                let _ = st.config.save();
                st.config.control_center.night_light_temp
            };
            set_night_light(on, temp);
        }
    }));
    card.append(&make_slider_row("Default Night Light Temperature", 2400.0, 6500.0, 100.0, f64::from(cc.night_light_temp), "K", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.control_center.night_light_temp = v.round() as i32;
            let _ = st.config.save();
        }
    }));
    root.append(&card);

    let act_card = make_section_card("Custom Quick Actions", None);
    let row = GtkBox::new(Orientation::Horizontal, 8);
    let e_lbl = Entry::builder().placeholder_text("Tile label").build();
    let e_cmd = Entry::builder().placeholder_text("Shell command").hexpand(true).build();
    let add = Button::with_label("Add Tile");
    add.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        let el = e_lbl.clone();
        let ec = e_cmd.clone();
        add.connect_clicked(move |_| {
            let label = el.text().trim().to_string();
            let command = ec.text().trim().to_string();
            if !label.is_empty() && !command.is_empty() {
                let mut st = st_c.borrow_mut();
                st.config.control_center.custom_actions.push(QuickAction { label, command });
                let _ = st.config.save();
                el.set_text("");
                ec.set_text("");
            }
        });
    }
    row.append(&e_lbl);
    row.append(&e_cmd);
    row.append(&add);
    act_card.append(&row);
    root.append(&act_card);
    root
}

// Page 15: Spotlight Command Palette
pub fn page_spotlight(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let lc = state.borrow().config.launcher.clone();

    let card = make_section_card("Spotlight Palette (`SUPER+SPACE`)", None);
    card.append(&make_slider_row("Palette Width", 480.0, 820.0, 20.0, f64::from(lc.width), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.width = v.round() as i32;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Max Visible Results", 4.0, 14.0, 1.0, lc.max_results as f64, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.max_results = v.round() as usize;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Frequency Ranking", "Boost frequently launched applications to the top.", lc.frequency_ranking, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.frequency_ranking = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("= Inline Math Calculator", "Evaluate arithmetic expressions like `= (1920 / 16) * 9`.", lc.enable_calc, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.enable_calc = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("> Shell Command Runner", "Dispatch commands directly under Hyprland session.", lc.enable_shell, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.enable_shell = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("@ Window Jumper", "Jump directly to any open Hyprland window across workspaces.", lc.enable_windows, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.enable_windows = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("/ File Search (fd)", "Fast home-directory file lookup backed by `fd`.", lc.enable_files, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.enable_files = on;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("! Clipboard Search & : Symbols", "Inline cliphist lookup and technical symbol picker.", lc.enable_clipboard, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.launcher.enable_clipboard = on;
            st.config.launcher.enable_symbols = on;
            let _ = st.config.save();
        }
    }));
    root.append(&card);
    root
}

// Page 16: Notifications & OSD Studio
pub fn page_notifications(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let nc = state.borrow().config.notifications.clone();

    let card = make_section_card("Native DBus Notification Daemon & OSD", None);
    card.append(&make_dropdown_row("Toast Corner", &["top-right", "top-left", "bottom-right", "bottom-left"], &nc.corner, {
        let st_c = Rc::clone(&state);
        move |val| {
            let mut st = st_c.borrow_mut();
            st.config.notifications.corner = val;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Toast Width", 280.0, 440.0, 8.0, f64::from(nc.toast_width), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.notifications.toast_width = v.round() as i32;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Max Visible Toasts", 1.0, 8.0, 1.0, nc.max_visible as f64, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.notifications.max_visible = v.round() as usize;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Normal Urgency Timeout", 1500.0, 12000.0, 500.0, nc.timeout_normal_ms as f64, "ms", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.notifications.timeout_normal_ms = v.round() as u64;
            let _ = st.config.save();
        }
    }));
    card.append(&make_toggle_row("Animated Pill OSDs", "Show live pill overlays for volume, brightness, zoom, and power modes.", nc.osd_enabled, {
        let st_c = Rc::clone(&state);
        move |on| {
            let mut st = st_c.borrow_mut();
            st.config.notifications.osd_enabled = on;
            let _ = st.config.save();
        }
    }));

    let test_btn = Button::with_label("Send Test Notification");
    test_btn.add_css_class("aether-btn-accent");
    test_btn.connect_clicked(|_| {
        let _ = std::process::Command::new("notify-send")
            .args(["Aether Notification Daemon", "Live toast verified via DBus."])
            .spawn();
    });
    card.append(&test_btn);
    root.append(&card);
    root
}

// Page 17: Lockscreen & Idle Studio (Safe Non-Locking Live Preview + hypridle)
pub fn page_lockscreen(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let lc = state.borrow().config.lockscreen.clone();

    let preview_card = make_section_card(
        "Safe Non-Locking Lockscreen Preview",
        Some("Preview clock typography, greeting, weather, and fingerprint indicator without locking your session."),
    );
    let pv = DrawingArea::new();
    pv.set_content_height(180);
    pv.set_hexpand(true);
    {
        let st_c = Rc::clone(&state);
        pv.set_draw_func(move |_, cr, w, h| {
            let st = st_c.borrow();
            let (wf, hf) = (f64::from(w), f64::from(h));
            let (br, bg, bb) = st.palette.bg.as_f64();
            let (pr, pg, pb) = st.palette.primary.as_f64();
            let (tr, tg, tb) = st.palette.text_primary.as_f64();

            rounded_rect_path(cr, 0.0, 0.0, wf, hf, 14.0);
            cr.clip();
            let g = cairo::LinearGradient::new(0.0, 0.0, wf, hf);
            g.add_color_stop_rgb(0.0, br * 0.8 + pr * 0.2, bg * 0.8 + pg * 0.2, bb * 0.8 + pb * 0.2);
            g.add_color_stop_rgb(1.0, br, bg, bb);
            let _ = cr.set_source(&g);
            let _ = cr.paint();

            let fmt = if st.config.lockscreen.format_24h { "%H:%M" } else { "%I:%M %p" };
            let time_s = Local::now().format(fmt).to_string();
            cr.select_font_face(&st.config.typography.display_font, cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size((f64::from(st.config.lockscreen.clock_size) * 0.56).clamp(28.0, 56.0));
            cr.set_source_rgba(tr, tg, tb, 0.96);
            if let Ok(ext) = cr.text_extents(&time_s) {
                cr.move_to((wf - ext.width()) * 0.5, 76.0);
                let _ = cr.show_text(&time_s);
            }

            if st.config.lockscreen.show_greeting {
                cr.set_font_size(13.0);
                cr.set_source_rgba(tr, tg, tb, 0.72);
                if let Ok(ext) = cr.text_extents(&st.config.lockscreen.greeting_text) {
                    cr.move_to((wf - ext.width()) * 0.5, 102.0);
                    let _ = cr.show_text(&st.config.lockscreen.greeting_text);
                }
            }

            // Password capsule mockup + fingerprint ring
            rounded_rect_path(cr, wf * 0.5 - 90.0, 122.0, 180.0, 28.0, 14.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
            let _ = cr.fill();
            if st.config.lockscreen.fingerprint_ring {
                cr.set_line_width(1.8);
                cr.set_source_rgba(pr, pg, pb, 0.90);
                cr.arc(wf * 0.5, 164.0, 8.0, 0.0, std::f64::consts::PI * 2.0);
                let _ = cr.stroke();
            }
        });
    }
    preview_card.append(&pv);
    root.append(&preview_card);

    let card = make_section_card("Lockscreen Appearance & hypridle Timers", None);
    card.append(&make_toggle_row("24-Hour Clock", "Switch between 24h and 12h time display.", lc.format_24h, {
        let st_c = Rc::clone(&state);
        let p = pv.clone();
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.lockscreen.format_24h = on;
                let _ = st.config.save();
            }
            p.queue_draw();
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Clock Font Size", 48.0, 128.0, 4.0, f64::from(lc.clock_size), "px", {
        let st_c = Rc::clone(&state);
        let p = pv.clone();
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.lockscreen.clock_size = v.round() as i32;
                let _ = st.config.save();
            }
            p.queue_draw();
        }
    }));
    card.append(&make_toggle_row("Fingerprint Ring Prompt (fprintd)", "Display biometric readiness ring under password prompt.", lc.fingerprint_ring, {
        let st_c = Rc::clone(&state);
        let p = pv.clone();
        move |on| {
            {
                let mut st = st_c.borrow_mut();
                st.config.lockscreen.fingerprint_ring = on;
                let _ = st.config.save();
            }
            p.queue_draw();
        }
    }));
    card.append(&make_slider_row("Idle Lock Timeout (AC)", 60.0, 1800.0, 60.0, f64::from(lc.idle_lock_ac_sec), "s", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.lockscreen.idle_lock_ac_sec = v.round() as u32;
            let _ = st.config.save();
        }
    }));
    card.append(&make_slider_row("Idle Lock Timeout (Battery)", 60.0, 900.0, 30.0, f64::from(lc.idle_lock_bat_sec), "s", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.lockscreen.idle_lock_bat_sec = v.round() as u32;
            let _ = st.config.save();
        }
    }));

    let write_idle = Button::with_label("Sync hypridle.conf");
    write_idle.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        write_idle.connect_clicked(move |b| {
            apply_hypridle_config(&st_c.borrow().config);
            b.set_label("hypridle.conf Updated");
        });
    }
    card.append(&write_idle);
    root.append(&card);
    root
}
