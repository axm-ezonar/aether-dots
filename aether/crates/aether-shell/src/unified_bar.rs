use aether_core::hyprland::focus_workspace;
use aether_core::spawn_bg;
use aether_ui::glass::{GlassRenderParams, draw_liquid_glass_panel};
use aether_ui::icons::{
    draw_aether_mark, draw_app_badge_dot, draw_battery_icon, draw_bell_icon,
    draw_control_sliders_icon, draw_volume_icon, draw_wifi_icon,
};
use cairo::{RectangleInt, Region};
use chrono::Local;
use gdk4::prelude::SurfaceExt;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, Box as GtkBox, Button, CenterBox, DrawingArea, EventControllerScroll,
    EventControllerScrollFlags, GestureClick, GestureDrag, Label, Orientation, Overlay,
    PropagationPhase, Revealer, RevealerTransitionType, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::dropdowns::{DropdownController, build_dropdown_content};
use crate::state::{ActionSlot, DropdownKind, IslandMode, SettingsOpener, SharedState};

pub struct UnifiedBarHandle {
    pub rebuild_ui: Rc<dyn Fn()>,
    pub set_dropdown: Rc<dyn Fn(DropdownKind)>,
    pub toggle_dropdown: Rc<dyn Fn(DropdownKind)>,
    pub close_dropdown: Rc<dyn Fn()>,
    pub open_settings_cb: SettingsOpener,
    pub open_launcher_cb: ActionSlot,
}

#[derive(Clone, Default)]
struct LiveWidgets {
    active_win_lbl: Option<Label>,
    telemetry_lbl: Option<Label>,
    audio_lbl: Option<Label>,
    battery_lbl: Option<Label>,
    clock_lbl: Option<Label>,
    zoom_btn: Option<Button>,
    control_btn: Option<Button>,
    icon_areas: Vec<DrawingArea>,
}

pub fn build_unified_bar(app: &Application, state: SharedState) -> UnifiedBarHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");

    window.init_layer_shell();
    window.set_namespace(Some("aether-bar"));
    window.set_layer(Layer::Top);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_keyboard_mode(KeyboardMode::None);

    let (init_bar_h, init_margin_top, init_mon_w) = {
        let st = state.borrow();
        (
            st.config.bar.height,
            st.config.bar.margin_top,
            st.hypr.monitor_width.max(1280),
        )
    };
    window.set_exclusive_zone(init_bar_h + init_margin_top);
    // Keep the collapsed layer-shell surface strictly to the compact bar height (~48px)
    // so Hyprland never blurs 640px of desktop behind it on Intel UHD 620.
    window.set_default_size(init_mon_w, init_bar_h + init_margin_top + 2);

    let open_settings_cb: SettingsOpener = Rc::new(RefCell::new(None));
    let open_launcher_cb: ActionSlot = Rc::new(RefCell::new(None));

    // Main vertical stack inside ONE persistent layer-shell surface:
    // Row 1: Compact Bar Overlay (bar glass canvas + interactive CenterBox)
    // Row 2: GPU-composited Revealer hosting the in-place Liquid Glass dropdown panel
    let root_vbox = GtkBox::new(Orientation::Vertical, 0);
    root_vbox.set_hexpand(true);
    root_vbox.set_vexpand(true);

    let bar_overlay = Overlay::new();
    bar_overlay.set_hexpand(true);
    bar_overlay.set_valign(Align::Start);

    // Compact Cairo canvas sized ONLY to the Top Bar strip (~48px tall instead of 700px)
    // so drawing uses 14x less CPU and stays silky 60 FPS on Intel UHD 620.
    let bar_canvas = DrawingArea::new();
    bar_canvas.set_hexpand(true);
    bar_canvas.set_content_height(init_bar_h + init_margin_top + 2);
    {
        let st_ref = Rc::clone(&state);
        bar_canvas.set_draw_func(move |_, cr, w, _h| {
            let st = st_ref.borrow();
            let wf = f64::from(w);
            let bar_h = f64::from(st.config.bar.height);
            let mt = if st.config.bar.style == "docked" {
                0.0
            } else {
                f64::from(st.config.bar.margin_top)
            };
            let mh = if st.config.bar.style == "docked" {
                0.0
            } else {
                f64::from(st.config.bar.margin_horizontal)
            };
            let radius = if st.config.bar.style == "docked" {
                0.0
            } else {
                f64::from(st.config.theme.corner_radius)
            };
            let iw = f64::from(st.config.island.idle_width).clamp(180.0, wf * 0.36);

            if st.config.bar.style == "split-islands" {
                let side_w = ((wf - mh * 2.0 - iw - 32.0) * 0.5).max(160.0);
                draw_liquid_glass_panel(
                    cr,
                    &GlassRenderParams {
                        x: mh,
                        y: mt,
                        w: side_w,
                        h: bar_h,
                        radius,
                        cfg: &st.config,
                        palette: &st.palette,
                        pointer: None,
                        elevated: false,
                    },
                );
                draw_liquid_glass_panel(
                    cr,
                    &GlassRenderParams {
                        x: wf - mh - side_w,
                        y: mt,
                        w: side_w,
                        h: bar_h,
                        radius,
                        cfg: &st.config,
                        palette: &st.palette,
                        pointer: None,
                        elevated: false,
                    },
                );
            } else {
                draw_liquid_glass_panel(
                    cr,
                    &GlassRenderParams {
                        x: mh,
                        y: mt,
                        w: (wf - mh * 2.0).max(200.0),
                        h: bar_h,
                        radius,
                        cfg: &st.config,
                        palette: &st.palette,
                        pointer: None,
                        elevated: false,
                    },
                );
            }

            // Centered Dynamic Island squircle capsule inside the bar
            let ih = f64::from(st.config.island.idle_height).clamp(24.0, bar_h - 6.0);
            let ix = (wf - iw) * 0.5;
            let iy = mt + (bar_h - ih) * 0.5;
            let ir = f64::from(st.config.island.corner_radius).min(ih * 0.5);
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: ix,
                    y: iy,
                    w: iw,
                    h: ih,
                    radius: ir,
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: true,
                },
            );
        });
    }
    bar_overlay.set_child(Some(&bar_canvas));

    let bar_row = CenterBox::new();
    bar_row.set_hexpand(true);
    bar_row.set_height_request(init_bar_h);
    bar_row.set_margin_top(init_margin_top);
    bar_row.set_margin_start(18);
    bar_row.set_margin_end(18);
    bar_row.set_valign(Align::Start);

    let left_zone = GtkBox::new(Orientation::Horizontal, 6);
    left_zone.set_valign(Align::Center);
    left_zone.set_halign(Align::Start);

    let center_zone = GtkBox::new(Orientation::Horizontal, 0);
    center_zone.set_valign(Align::Center);
    center_zone.set_halign(Align::Center);

    let right_zone = GtkBox::new(Orientation::Horizontal, 5);
    right_zone.set_valign(Align::Center);
    right_zone.set_halign(Align::End);

    bar_row.set_start_widget(Some(&left_zone));
    bar_row.set_center_widget(Some(&center_zone));
    bar_row.set_end_widget(Some(&right_zone));
    bar_overlay.add_overlay(&bar_row);
    root_vbox.append(&bar_overlay);

    // Unified in-place drop-down Revealer inside the EXACT SAME layer-shell window
    let dropdown_revealer = Revealer::new();
    dropdown_revealer.set_transition_type(RevealerTransitionType::SlideDown);
    dropdown_revealer.set_transition_duration(210);
    dropdown_revealer.set_reveal_child(false);
    dropdown_revealer.set_valign(Align::Start);
    dropdown_revealer.set_margin_top(8);

    let dropdown_host = GtkBox::new(Orientation::Vertical, 0);
    dropdown_host.add_css_class("aether-dropdown-glass");
    dropdown_revealer.set_child(Some(&dropdown_host));
    root_vbox.append(&dropdown_revealer);

    window.set_child(Some(&root_vbox));

    // Dynamic Wayland input-region masking:
    // Collapsed -> ONLY the top ~48px bar captures clicks/touches; desktop below gets 100% pass-through.
    // Expanded  -> captures bar + dropdown area + click-outside dismissal band.
    let last_input_expanded = Rc::new(Cell::new(None::<bool>));
    let update_input_region = {
        let win_ref = window.clone();
        let st_ref = Rc::clone(&state);
        let last_exp = Rc::clone(&last_input_expanded);
        Rc::new(move |force: bool| {
            let Some(surface) = win_ref.surface() else {
                return;
            };
            let st = st_ref.borrow();
            let expanded = st.active_dropdown != DropdownKind::None;
            if !force && last_exp.get() == Some(expanded) {
                return;
            }
            last_exp.set(Some(expanded));

            let mon_w = win_ref.width().max(st.hypr.monitor_width).max(1280);
            let bar_total_h = st.config.bar.height + st.config.bar.margin_top + 2;
            let region = if expanded {
                Region::create_rectangle(&RectangleInt::new(0, 0, mon_w, 640))
            } else {
                Region::create_rectangle(&RectangleInt::new(0, 0, mon_w, bar_total_h))
            };
            surface.set_input_region(Some(&region));
        })
    };

    // Dynamic Island capsule button (centered inside bar_row via CenterBox)
    let island_btn = Button::new();
    island_btn.add_css_class("aether-transparent");
    island_btn.set_has_frame(false);
    let island_box = GtkBox::new(Orientation::Horizontal, 8);
    island_box.set_halign(Align::Center);
    island_box.set_valign(Align::Center);
    let island_title = Label::new(Some("Aether"));
    island_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    island_title.set_max_width_chars(24);
    let island_badge = Label::new(None);
    island_badge.add_css_class("aether-mono");
    island_badge.add_css_class("aether-muted");
    let island_rec = Label::new(Some("REC"));
    island_rec.add_css_class("aether-recording-pill");
    island_rec.set_visible(false);
    island_box.append(&island_rec);
    island_box.append(&island_title);
    island_box.append(&island_badge);
    island_btn.set_child(Some(&island_box));
    center_zone.append(&island_btn);

    let dropdown_controller = Rc::new(RefCell::new(DropdownController::default()));
    let spectrum_timer_active = Rc::new(Cell::new(false));
    let ensure_spectrum_timer: Rc<dyn Fn()> = {
        let active = Rc::clone(&spectrum_timer_active);
        let st_ref = Rc::clone(&state);
        let ctrl_ref = Rc::clone(&dropdown_controller);
        Rc::new(move || {
            if active.get() {
                return;
            }
            active.set(true);
            let active_in = Rc::clone(&active);
            let st_in = Rc::clone(&st_ref);
            let ctrl_in = Rc::clone(&ctrl_ref);
            glib::timeout_add_local(Duration::from_millis(33), move || {
                if !st_in.borrow().should_run_spectrum() {
                    active_in.set(false);
                    return glib::ControlFlow::Break;
                }
                ctrl_in.borrow().queue_spectrum_draw();
                glib::ControlFlow::Continue
            });
        })
    };

    let drop_geom = Rc::new(Cell::new((0.0f64, 0.0f64, 0.0f64))); // (x, w, h)
    let live_widgets = Rc::new(RefCell::new(LiveWidgets::default()));

    let set_dropdown: Rc<dyn Fn(DropdownKind)> = {
        let st_ref = Rc::clone(&state);
        let rev_ref = dropdown_revealer.clone();
        let dh_ref = dropdown_host.clone();
        let win_ref = window.clone();
        let upd_reg = Rc::clone(&update_input_region);
        let ctrl_ref = Rc::clone(&dropdown_controller);
        let open_settings = Rc::clone(&open_settings_cb);
        let spec_timer = Rc::clone(&ensure_spectrum_timer);
        let geom_ref = Rc::clone(&drop_geom);
        let live_ref = Rc::clone(&live_widgets);

        Rc::new(move |kind: DropdownKind| {
            {
                let mut st = st_ref.borrow_mut();
                st.active_dropdown = kind;
                st.island_mode = match kind {
                    DropdownKind::IslandDeck => IslandMode::Expanded,
                    _ => IslandMode::Idle,
                };
                st.sync_spectrum_lifecycle();
            }

            // Update control-center trigger highlight in-place
            if let Some(ref btn) = live_ref.borrow().control_btn {
                if kind == DropdownKind::ControlCenter {
                    btn.remove_css_class("aether-bar-pill");
                    btn.add_css_class("aether-bar-pill-active");
                } else {
                    btn.remove_css_class("aether-bar-pill-active");
                    btn.add_css_class("aether-bar-pill");
                }
            }

            if kind == DropdownKind::None {
                rev_ref.set_reveal_child(false);
                win_ref.set_keyboard_mode(KeyboardMode::None);
                geom_ref.set((0.0, 0.0, 0.0));
                let (mon_w, bar_total_h) = {
                    let st = st_ref.borrow();
                    (
                        win_ref.width().max(st.hypr.monitor_width).max(1280),
                        st.config.bar.height + st.config.bar.margin_top + 2,
                    )
                };
                while let Some(child) = dh_ref.first_child() {
                    dh_ref.remove(&child);
                }
                dh_ref.set_size_request(0, 0);
                win_ref.set_default_size(mon_w, bar_total_h);
                upd_reg(true);
                return;
            }

            let (dw, dh, align_x, kb_mode) = match kind {
                DropdownKind::Dashboard => (780, 456, 0.5, KeyboardMode::OnDemand),
                DropdownKind::ControlCenter => (460, 520, 1.0, KeyboardMode::OnDemand),
                DropdownKind::Calendar => (420, 400, 1.0, KeyboardMode::OnDemand),
                DropdownKind::Notifications => (400, 440, 1.0, KeyboardMode::OnDemand),
                DropdownKind::AudioMixer => (420, 440, 1.0, KeyboardMode::OnDemand),
                DropdownKind::Clipboard => (500, 460, 0.5, KeyboardMode::Exclusive),
                DropdownKind::ProcessMonitor => (540, 450, 1.0, KeyboardMode::Exclusive),
                DropdownKind::IslandDeck => (480, 210, 0.5, KeyboardMode::OnDemand),
                DropdownKind::None => (0, 0, 0.5, KeyboardMode::None),
            };

            let (mh, mon_w, bar_total_h) = {
                let st = st_ref.borrow();
                (
                    st.config.bar.margin_horizontal,
                    win_ref.width().max(st.hypr.monitor_width).max(1280),
                    st.config.bar.height + st.config.bar.margin_top + 2,
                )
            };

            win_ref.set_default_size(mon_w, (bar_total_h + dh + 24).min(640));
            dh_ref.set_size_request(dw, dh);
            let dx = if (align_x - 0.5f64).abs() < 0.05 {
                rev_ref.set_halign(Align::Center);
                rev_ref.set_margin_start(0);
                rev_ref.set_margin_end(0);
                f64::from(mon_w - dw) * 0.5
            } else {
                rev_ref.set_halign(Align::End);
                rev_ref.set_margin_start(0);
                rev_ref.set_margin_end(mh);
                f64::from(mon_w - mh - dw)
            };
            geom_ref.set((dx, f64::from(dw), f64::from(dh)));

            while let Some(child) = dh_ref.first_child() {
                dh_ref.remove(&child);
            }

            let close_self: Rc<dyn Fn()> = {
                let st_c = Rc::clone(&st_ref);
                let rev_c = rev_ref.clone();
                let dh_c = dh_ref.clone();
                let win_c = win_ref.clone();
                let upd_c = Rc::clone(&upd_reg);
                let geom_c = Rc::clone(&geom_ref);
                let live_c = Rc::clone(&live_ref);
                Rc::new(move || {
                    {
                        let mut st = st_c.borrow_mut();
                        st.active_dropdown = DropdownKind::None;
                        st.island_mode = IslandMode::Idle;
                        st.sync_spectrum_lifecycle();
                    }
                    if let Some(ref btn) = live_c.borrow().control_btn {
                        btn.remove_css_class("aether-bar-pill-active");
                        btn.add_css_class("aether-bar-pill");
                    }
                    rev_c.set_reveal_child(false);
                    while let Some(child) = dh_c.first_child() {
                        dh_c.remove(&child);
                    }
                    dh_c.set_size_request(0, 0);
                    win_c.set_keyboard_mode(KeyboardMode::None);
                    geom_c.set((0.0, 0.0, 0.0));
                    let (mw, bh) = {
                        let st = st_c.borrow();
                        (
                            win_c.width().max(st.hypr.monitor_width).max(1280),
                            st.config.bar.height + st.config.bar.margin_top + 2,
                        )
                    };
                    win_c.set_default_size(mw, bh);
                    upd_c(true);
                })
            };

            let content = build_dropdown_content(
                kind,
                Rc::clone(&st_ref),
                close_self,
                Rc::clone(&open_settings),
                Rc::clone(&ctrl_ref),
            );
            dh_ref.append(&content);
            win_ref.set_keyboard_mode(kb_mode);
            upd_reg(true);
            rev_ref.set_reveal_child(true);

            if st_ref.borrow().should_run_spectrum() {
                spec_timer();
            }
        })
    };

    let toggle_dropdown: Rc<dyn Fn(DropdownKind)> = {
        let st_ref = Rc::clone(&state);
        let set_dd = Rc::clone(&set_dropdown);
        Rc::new(move |kind: DropdownKind| {
            let cur = st_ref.borrow().active_dropdown;
            if cur == kind {
                set_dd(DropdownKind::None);
            } else {
                set_dd(kind);
            }
        })
    };

    let close_dropdown: Rc<dyn Fn()> = {
        let set_dd = Rc::clone(&set_dropdown);
        Rc::new(move || set_dd(DropdownKind::None))
    };

    // Click/tap outside active dropdown closes it cleanly without eating bar button taps
    {
        let st_ref = Rc::clone(&state);
        let close_dd = Rc::clone(&close_dropdown);
        let geom_ref = Rc::clone(&drop_geom);
        let click = GestureClick::new();
        click.set_propagation_phase(PropagationPhase::Bubble);
        click.connect_released(move |_, _, x, y| {
            let st = st_ref.borrow();
            if st.active_dropdown == DropdownKind::None {
                return;
            }
            let bar_bottom = f64::from(st.config.bar.height + st.config.bar.margin_top + 6);
            drop(st);
            if y <= bar_bottom {
                return;
            }
            let (dx, dw, dh) = geom_ref.get();
            let inside = x >= dx && x <= dx + dw && y >= bar_bottom && y <= bar_bottom + dh + 16.0;
            if !inside {
                close_dd();
            }
        });
        root_vbox.add_controller(click);
    }

    // Escape closes active dropdown
    {
        let key_ctl = gtk4::EventControllerKey::new();
        let close_dd = Rc::clone(&close_dropdown);
        key_ctl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk4::Key::Escape {
                close_dd();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(key_ctl);
    }

    // Dynamic Island tap/click expands Island Deck smoothly
    {
        let toggle_dd = Rc::clone(&toggle_dropdown);
        let st_ref = Rc::clone(&state);
        island_btn.connect_clicked(move |_| {
            if st_ref.borrow().config.island.click_expand {
                toggle_dd(DropdownKind::IslandDeck);
            }
        });
    }

    // Touchscreen swipe-down on empty bar area (Bubble phase so button taps always win cleanly!)
    {
        let drag = GestureDrag::new();
        drag.set_propagation_phase(PropagationPhase::Bubble);
        let st_ref = Rc::clone(&state);
        let set_dd = Rc::clone(&set_dropdown);
        let win_ref = window.clone();
        let start_x = Rc::new(Cell::new(0.0f64));
        let sx_b = Rc::clone(&start_x);
        drag.connect_drag_begin(move |_, x, _| {
            sx_b.set(x);
        });
        drag.connect_drag_end(move |_, _dx, dy| {
            if dy < 44.0 {
                return;
            }
            let st = st_ref.borrow();
            let wf = f64::from(win_ref.width().max(st.hypr.monitor_width));
            if start_x.get() > wf * 0.68 && st.config.input.edge_swipe_control {
                drop(st);
                set_dd(DropdownKind::ControlCenter);
            } else if st.config.input.edge_swipe_dashboard {
                drop(st);
                set_dd(DropdownKind::Dashboard);
            }
        });
        bar_row.add_controller(drag);
    }

    let last_ws_scroll = Rc::new(RefCell::new(Instant::now() - Duration::from_secs(1)));
    let ws_box_holder: Rc<RefCell<Option<GtkBox>>> = Rc::new(RefCell::new(None));
    let last_layout_sig = Rc::new(RefCell::new(String::new()));
    let last_ws_sig = Rc::new(RefCell::new(String::new()));

    // Smart incremental updater:
    // - Updates labels and icon DrawingAreas IN-PLACE (zero destroyed buttons under your finger!)
    // - Rebuilds workspace pills ONLY when workspaces/windows actually change
    // - Rebuilds bar modules ONLY when bar config/theme actually changes
    let rebuild_ui: Rc<dyn Fn()> = {
        let st_ref = Rc::clone(&state);
        let win_ref = window.clone();
        let bar_ref = bar_row.clone();
        let left_ref = left_zone.clone();
        let right_ref = right_zone.clone();
        let canvas_ref = bar_canvas.clone();
        let island_title_ref = island_title.clone();
        let island_badge_ref = island_badge.clone();
        let island_rec_ref = island_rec.clone();
        let toggle_dd = Rc::clone(&toggle_dropdown);
        let open_launcher = Rc::clone(&open_launcher_cb);
        let last_scroll = Rc::clone(&last_ws_scroll);
        let upd_reg = Rc::clone(&update_input_region);
        let ctrl_ref = Rc::clone(&dropdown_controller);
        let live_ref = Rc::clone(&live_widgets);
        let ws_holder = Rc::clone(&ws_box_holder);
        let layout_sig_ref = Rc::clone(&last_layout_sig);
        let ws_sig_ref = Rc::clone(&last_ws_sig);

        Rc::new(move || {
            let st = st_ref.borrow();
            let bar_h = st.config.bar.height;
            let mt = if st.config.bar.style == "docked" {
                0
            } else {
                st.config.bar.margin_top
            };
            let mh = if st.config.bar.style == "docked" {
                10
            } else {
                st.config.bar.margin_horizontal + 8
            };
            win_ref.set_exclusive_zone(bar_h + mt);
            bar_ref.set_height_request(bar_h);
            bar_ref.set_margin_top(mt);
            bar_ref.set_margin_start(mh);
            bar_ref.set_margin_end(mh);
            canvas_ref.set_content_height(bar_h + mt + 2);

            // Update Dynamic Island text in-place
            island_rec_ref.set_visible(st.recording && st.config.island.show_recording);
            if st.pomodoro_running && st.config.island.show_pomodoro {
                let mins = st.pomodoro_remaining_sec / 60;
                let secs = st.pomodoro_remaining_sec % 60;
                island_title_ref.set_text("Focus Timer");
                island_badge_ref.set_text(&format!("{mins:02}:{secs:02}"));
            } else if let Some(ref m) = st.media
                && !m.title.is_empty()
            {
                island_title_ref.set_text(&m.title);
                island_badge_ref.set_text(if m.status == "Playing" { "PLAY" } else { "PAUSED" });
            } else if st.game_mode {
                island_title_ref.set_text("Game Mode");
                island_badge_ref.set_text("PERF");
            } else if st.focus_mode {
                island_title_ref.set_text("Focus Mode");
                island_badge_ref.set_text("DEEP");
            } else {
                let active_title = if st.hypr.active_window_title.is_empty() {
                    "Desktop"
                } else {
                    st.hypr.active_window_title.as_str()
                };
                island_title_ref.set_text(active_title);
                island_badge_ref.set_text("");
            }

            let layout_sig = format!(
                "{:?}|{:?}|{:?}|{}|{}|{}|{}",
                st.config.bar.left_modules,
                st.config.bar.right_modules,
                st.config.bar.hidden_modules,
                st.config.icons.battery_style,
                st.config.icons.show_battery_percent,
                st.config.workspaces.pill_geometry,
                st.theme_revision
            );
            let ws_sig = format!(
                "{}|{:?}|{}",
                st.hypr.active_workspace_id,
                st.hypr
                    .workspaces
                    .iter()
                    .map(|w| (
                        w.id,
                        w.active,
                        w.windows.iter().map(|c| c.class.clone()).collect::<Vec<_>>()
                    ))
                    .collect::<Vec<_>>(),
                st.theme_revision
            );
            let need_full_layout = *layout_sig_ref.borrow() != layout_sig;
            let need_ws_rebuild = need_full_layout || *ws_sig_ref.borrow() != ws_sig;

            let left_mods = st.config.bar.left_modules.clone();
            let right_mods = st.config.bar.right_modules.clone();
            let hidden = st.config.bar.hidden_modules.clone();
            drop(st);

            if need_full_layout {
                *layout_sig_ref.borrow_mut() = layout_sig;
                *live_ref.borrow_mut() = LiveWidgets::default();
                *ws_holder.borrow_mut() = None;
                clear_box(&left_ref);
                clear_box(&right_ref);

                for module in left_mods {
                    if hidden.contains(&module) {
                        continue;
                    }
                    if let Some(w) = build_static_bar_module(
                        &module,
                        Rc::clone(&st_ref),
                        Rc::clone(&toggle_dd),
                        Rc::clone(&open_launcher),
                        Rc::clone(&last_scroll),
                        Rc::clone(&live_ref),
                        Rc::clone(&ws_holder),
                    ) {
                        left_ref.append(&w);
                    }
                }
                for module in right_mods {
                    if hidden.contains(&module) {
                        continue;
                    }
                    if let Some(w) = build_static_bar_module(
                        &module,
                        Rc::clone(&st_ref),
                        Rc::clone(&toggle_dd),
                        Rc::clone(&open_launcher),
                        Rc::clone(&last_scroll),
                        Rc::clone(&live_ref),
                        Rc::clone(&ws_holder),
                    ) {
                        right_ref.append(&w);
                    }
                }
            }

            if need_ws_rebuild {
                *ws_sig_ref.borrow_mut() = ws_sig;
                if let Some(ref ws_box) = *ws_holder.borrow() {
                    rebuild_workspace_pills(ws_box, &st_ref);
                }
            }

            // In-place fast text & icon repaint (zero widget allocation, zero interrupted touches!)
            {
                let st = st_ref.borrow();
                let lw = live_ref.borrow();
                if let Some(ref lbl) = lw.active_win_lbl {
                    lbl.set_text(if st.hypr.active_window_class.is_empty() {
                        "Desktop"
                    } else {
                        st.hypr.active_window_class.as_str()
                    });
                }
                if let Some(ref lbl) = lw.telemetry_lbl {
                    lbl.set_text(&format!(
                        "CPU {:2.0}%  RAM {:2.0}%",
                        st.telemetry.cpu_percent, st.telemetry.ram_percent
                    ));
                }
                if let Some(ref lbl) = lw.audio_lbl {
                    lbl.set_text(&format!("{:.0}%", st.audio.output_volume));
                }
                if let Some(ref lbl) = lw.battery_lbl {
                    lbl.set_text(&format!("{:.0}%", st.battery.percent));
                }
                if let Some(ref lbl) = lw.clock_lbl {
                    let fmt = if st.config.lockscreen.format_24h {
                        "%a %d %b  %H:%M"
                    } else {
                        "%a %d %b  %I:%M %p"
                    };
                    lbl.set_text(&Local::now().format(fmt).to_string());
                }
                if let Some(ref btn) = lw.zoom_btn {
                    let show = st.config.display_zoom.show_hud_pill && st.zoom_factor > 1.02;
                    btn.set_visible(show);
                    if show {
                        btn.set_label(&format!("{:.2}x", st.zoom_factor));
                    }
                }
                for area in &lw.icon_areas {
                    area.queue_draw();
                }
            }

            ctrl_ref.borrow().queue_telemetry_draw();
            if need_full_layout {
                canvas_ref.queue_draw();
            }
            upd_reg(false);
        })
    };

    window.connect_map({
        let upd = Rc::clone(&update_input_region);
        let reb = Rc::clone(&rebuild_ui);
        move |_| {
            reb();
            upd(true);
        }
    });

    window.present();

    UnifiedBarHandle {
        rebuild_ui,
        set_dropdown,
        toggle_dropdown,
        close_dropdown,
        open_settings_cb,
        open_launcher_cb,
    }
}

fn clear_box(b: &GtkBox) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

fn rebuild_workspace_pills(container: &GtkBox, state: &SharedState) {
    clear_box(container);
    let st = state.borrow();
    let ws_cfg = st.config.workspaces.clone();
    let pal = st.palette.clone();

    for ws in &st.hypr.workspaces {
        let ws_id = ws.id;
        let active = ws.active;
        let btn = Button::new();
        btn.set_valign(Align::Center);
        btn.add_css_class(if active {
            "aether-ws-pill-active"
        } else {
            "aether-ws-pill"
        });

        let row = GtkBox::new(Orientation::Horizontal, 4);
        row.set_valign(Align::Center);
        match ws_cfg.pill_geometry.as_str() {
            "dot" => {
                row.append(&Label::new(Some(if active { "●" } else { "○" })));
            }
            "icons-only" => {
                if ws.windows.is_empty() {
                    row.append(&Label::new(Some(&ws_id.to_string())));
                }
            }
            _ => {
                let num = Label::new(Some(&ws_id.to_string()));
                num.add_css_class("aether-tnum");
                row.append(&num);
            }
        }

        if ws_cfg.pill_geometry != "dot" && ws_cfg.pill_geometry != "capsule" {
            for win in ws.windows.iter().take(3) {
                let icon = DrawingArea::new();
                icon.set_content_width(13);
                icon.set_content_height(13);
                icon.set_valign(Align::Center);
                let class_name = win.class.clone();
                let p_clone = pal.clone();
                icon.set_draw_func(move |_, cr, w, h| {
                    draw_app_badge_dot(
                        cr,
                        f64::from(w),
                        f64::from(h),
                        &class_name,
                        active,
                        &p_clone,
                    );
                });
                row.append(&icon);
            }
        }

        btn.set_child(Some(&row));
        btn.connect_clicked(move |_| {
            spawn_bg(move || {
                let _ = focus_workspace(&ws_id.to_string());
            });
        });
        container.append(&btn);
    }
}

fn build_static_bar_module(
    name: &str,
    state: SharedState,
    toggle_dd: Rc<dyn Fn(DropdownKind)>,
    open_launcher: ActionSlot,
    last_ws_scroll: Rc<RefCell<Instant>>,
    live_widgets: Rc<RefCell<LiveWidgets>>,
    ws_holder: Rc<RefCell<Option<GtkBox>>>,
) -> Option<gtk4::Widget> {
    let st = state.borrow();
    match name {
        "launcher" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let mark = DrawingArea::new();
            mark.set_content_width(18);
            mark.set_content_height(18);
            mark.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            mark.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_aether_mark(cr, f64::from(w), f64::from(h), &s.palette);
            });
            live_widgets.borrow_mut().icon_areas.push(mark.clone());
            btn.set_child(Some(&mark));
            btn.set_tooltip_text(Some("Spotlight Launcher (SUPER+SPACE)"));
            btn.connect_clicked(move |_| {
                if let Some(ref cb) = *open_launcher.borrow() {
                    cb();
                }
            });
            Some(btn.upcast())
        }
        "workspaces" => {
            let container = GtkBox::new(Orientation::Horizontal, 4);
            container.set_valign(Align::Center);
            container.add_css_class("aether-ws-container");

            // Debounced dynamic workspace scrolling (r+1 / r-1) off the GTK main thread
            let scroll = EventControllerScroll::new(
                EventControllerScrollFlags::VERTICAL | EventControllerScrollFlags::DISCRETE,
            );
            let st_s = Rc::clone(&state);
            scroll.connect_scroll(move |_, _dx, dy| {
                let (enabled, debounce_ms, invert) = {
                    let s = st_s.borrow();
                    (
                        s.config.workspaces.infinite_scroll,
                        s.config.workspaces.scroll_debounce_ms.max(40),
                        s.config.workspaces.invert_scroll,
                    )
                };
                if !enabled {
                    return glib::Propagation::Proceed;
                }
                let mut last = last_ws_scroll.borrow_mut();
                if last.elapsed() < Duration::from_millis(debounce_ms) {
                    return glib::Propagation::Stop;
                }
                if dy.abs() < 0.05 {
                    return glib::Propagation::Proceed;
                }
                *last = Instant::now();
                let forward = if invert { dy < 0.0 } else { dy > 0.0 };
                let target = if forward { "r+1" } else { "r-1" };
                spawn_bg(move || {
                    let _ = focus_workspace(target);
                });
                glib::Propagation::Stop
            });
            container.add_controller(scroll);

            *ws_holder.borrow_mut() = Some(container.clone());
            Some(container.upcast())
        }
        "active-window" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let lbl = Label::new(Some("Desktop"));
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            lbl.set_max_width_chars(20);
            live_widgets.borrow_mut().active_win_lbl = Some(lbl.clone());
            btn.set_child(Some(&lbl));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Dashboard));
            Some(btn.upcast())
        }
        "zoom-hud" => {
            let btn = Button::with_label("1.00x");
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-badge");
            btn.add_css_class("aether-mono");
            btn.set_visible(false);
            btn.set_tooltip_text(Some("Click to reset display zoom"));
            let st_z = Rc::clone(&state);
            btn.connect_clicked(move |b| {
                st_z.borrow_mut().zoom_factor = 1.0;
                b.set_visible(false);
                spawn_bg(|| {
                    let _ = aether_core::hyprland::set_cursor_zoom(1.0);
                });
            });
            live_widgets.borrow_mut().zoom_btn = Some(btn.clone());
            Some(btn.upcast())
        }
        "telemetry" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let lbl = Label::new(Some("CPU  0%  RAM  0%"));
            lbl.add_css_class("aether-mono");
            lbl.add_css_class("aether-secondary");
            live_widgets.borrow_mut().telemetry_lbl = Some(lbl.clone());
            btn.set_child(Some(&lbl));
            btn.set_tooltip_text(Some("Open Process Monitor"));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ProcessMonitor));
            Some(btn.upcast())
        }
        "audio" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let row = GtkBox::new(Orientation::Horizontal, 5);
            row.set_valign(Align::Center);
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            icon.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            icon.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_volume_icon(
                    cr,
                    f64::from(w),
                    f64::from(h),
                    s.audio.output_volume,
                    s.audio.output_muted,
                    s.config.icons.stroke_weight,
                    &s.palette,
                );
            });
            let lbl = Label::new(Some("100%"));
            lbl.add_css_class("aether-mono");
            lbl.add_css_class("aether-secondary");
            live_widgets.borrow_mut().icon_areas.push(icon.clone());
            live_widgets.borrow_mut().audio_lbl = Some(lbl.clone());
            row.append(&icon);
            row.append(&lbl);
            btn.set_child(Some(&row));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::AudioMixer));
            Some(btn.upcast())
        }
        "network" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            icon.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            icon.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_wifi_icon(
                    cr,
                    f64::from(w),
                    f64::from(h),
                    s.network.wifi_enabled,
                    s.network.signal,
                    s.config.icons.stroke_weight,
                    &s.palette,
                );
            });
            live_widgets.borrow_mut().icon_areas.push(icon.clone());
            btn.set_child(Some(&icon));
            btn.set_tooltip_text(Some("Wi-Fi & Network"));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ControlCenter));
            Some(btn.upcast())
        }
        "battery" => {
            if !st.battery.present {
                return None;
            }
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let row = GtkBox::new(Orientation::Horizontal, 6);
            row.set_valign(Align::Center);

            let style = st.config.icons.battery_style.clone();
            let icon = DrawingArea::new();
            icon.set_content_width(if style == "ring" { 20 } else { 28 });
            icon.set_content_height(18);
            icon.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            icon.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_battery_icon(
                    cr,
                    (f64::from(w), f64::from(h)),
                    s.battery.percent,
                    s.battery.charging,
                    &s.config.icons.battery_style,
                    s.config.icons.stroke_weight,
                    &s.palette,
                );
            });
            live_widgets.borrow_mut().icon_areas.push(icon.clone());
            row.append(&icon);

            if st.config.icons.show_battery_percent && style != "percentage-inside" {
                let lbl = Label::new(Some("100%"));
                lbl.add_css_class("aether-mono");
                lbl.add_css_class("aether-secondary");
                live_widgets.borrow_mut().battery_lbl = Some(lbl.clone());
                row.append(&lbl);
            }

            btn.set_child(Some(&row));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Dashboard));
            Some(btn.upcast())
        }
        "notifications" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            icon.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            icon.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_bell_icon(
                    cr,
                    f64::from(w),
                    f64::from(h),
                    s.notifications.len(),
                    s.config.control_center.dnd_enabled,
                    s.config.icons.stroke_weight,
                    &s.palette,
                );
            });
            live_widgets.borrow_mut().icon_areas.push(icon.clone());
            btn.set_child(Some(&icon));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Notifications));
            Some(btn.upcast())
        }
        "clock" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let lbl = Label::new(Some("00:00"));
            lbl.add_css_class("aether-tnum");
            live_widgets.borrow_mut().clock_lbl = Some(lbl.clone());
            btn.set_child(Some(&lbl));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Calendar));
            Some(btn.upcast())
        }
        "control-trigger" => {
            let btn = Button::new();
            btn.set_valign(Align::Center);
            btn.add_css_class("aether-bar-pill");
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            icon.set_valign(Align::Center);
            let st_d = Rc::clone(&state);
            icon.set_draw_func(move |_, cr, w, h| {
                let s = st_d.borrow();
                draw_control_sliders_icon(
                    cr,
                    f64::from(w),
                    f64::from(h),
                    s.active_dropdown == DropdownKind::ControlCenter,
                    s.config.icons.stroke_weight,
                    &s.palette,
                );
            });
            live_widgets.borrow_mut().icon_areas.push(icon.clone());
            live_widgets.borrow_mut().control_btn = Some(btn.clone());
            btn.set_child(Some(&icon));
            btn.set_tooltip_text(Some("Control Center (SUPER+C)"));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ControlCenter));
            Some(btn.upcast())
        }
        _ => None,
    }
}
