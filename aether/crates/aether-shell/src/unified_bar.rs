use aether_core::hyprland::focus_workspace;
use aether_ui::glass::{GlassRenderParams, concentric_radius, draw_liquid_glass_panel};
use aether_ui::icons::{
    draw_aether_mark, draw_app_badge_dot, draw_battery_icon, draw_bell_icon,
    draw_control_sliders_icon, draw_volume_icon, draw_wifi_icon,
};
use aether_ui::spring::Spring;
use cairo::{RectangleInt, Region};
use chrono::Local;
use gdk4::prelude::SurfaceExt;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, Box as GtkBox, Button, CenterBox, DrawingArea, EventControllerMotion,
    EventControllerScroll, EventControllerScrollFlags, GestureClick, GestureDrag, Label,
    Orientation, Overlay, Window,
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

#[derive(Clone)]
struct AnimState {
    island_w: Spring,
    island_h: Spring,
    dropdown_h: Spring,
    dropdown_alpha: Spring,
    pointer: Option<(f64, f64)>,
    last_frame_us: Option<i64>,
    dropdown_target_w: f64,
    dropdown_target_h: f64,
    dropdown_align_x: f64,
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

    let (init_bar_h, init_margin_top, init_mon_w, init_island_w, init_island_h, stiff, damp) = {
        let st = state.borrow();
        (
            st.config.bar.height,
            st.config.bar.margin_top,
            st.hypr.monitor_width.max(1280),
            f64::from(st.config.island.idle_width),
            f64::from(st.config.island.idle_height),
            st.config.island.spring_stiffness,
            st.config.island.spring_damping,
        )
    };
    window.set_exclusive_zone(init_bar_h + init_margin_top);
    window.set_default_size(init_mon_w, 700);

    let open_settings_cb: SettingsOpener = Rc::new(RefCell::new(None));
    let open_launcher_cb: ActionSlot = Rc::new(RefCell::new(None));

    let anim = Rc::new(RefCell::new(AnimState {
        island_w: Spring::new(init_island_w, stiff, damp),
        island_h: Spring::new(init_island_h, stiff, damp),
        dropdown_h: Spring::new(0.0, 260.0, 32.0),
        dropdown_alpha: Spring::new(0.0, 240.0, 30.0),
        pointer: None,
        last_frame_us: None,
        dropdown_target_w: 520.0,
        dropdown_target_h: 0.0,
        dropdown_align_x: 0.5,
    }));

    let root_overlay = Overlay::new();
    root_overlay.set_hexpand(true);
    root_overlay.set_vexpand(true);

    // Unified Liquid Glass backdrop canvas drawing both the Top Bar shell AND
    // the smoothly morphing in-place dropdown / Dynamic Island surface as ONE cohesive surface.
    let glass_canvas = DrawingArea::new();
    glass_canvas.set_hexpand(true);
    glass_canvas.set_vexpand(true);
    {
        let st_ref = Rc::clone(&state);
        let anim_ref = Rc::clone(&anim);
        glass_canvas.set_draw_func(move |_, cr, w, _h| {
            let st = st_ref.borrow();
            let a = anim_ref.borrow();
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

            if st.config.bar.style == "split-islands" {
                let side_w = ((wf - mh * 2.0 - a.island_w.value - 32.0) * 0.5).max(160.0);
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
                        pointer: a.pointer,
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
                        pointer: a.pointer,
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
                        pointer: a.pointer,
                        elevated: false,
                    },
                );
            }

            // Dynamic Island continuous squircle pill anchored inside Top Bar center
            let iw = a.island_w.value.clamp(160.0, wf - 48.0);
            let ih = a.island_h.value.clamp(24.0, 260.0);
            let ix = (wf - iw) * 0.5;
            let iy = mt + ((bar_h - f64::from(st.config.island.idle_height)) * 0.5).max(3.0);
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
                    pointer: a.pointer,
                    elevated: true,
                },
            );

            // Unified in-place drop-down Liquid Glass panel seamlessly expanding below the bar
            if a.dropdown_h.value > 6.0 && st.active_dropdown != DropdownKind::IslandDeck {
                let dw = a.dropdown_target_w.clamp(300.0, wf - mh * 2.0);
                let dh = a.dropdown_h.value;
                let dx = if (a.dropdown_align_x - 0.5).abs() < 0.05 {
                    (wf - dw) * 0.5
                } else if a.dropdown_align_x > 0.7 {
                    (wf - mh - dw).max(mh)
                } else {
                    mh
                };
                let dy = mt + bar_h + 6.0;
                draw_liquid_glass_panel(
                    cr,
                    &GlassRenderParams {
                        x: dx,
                        y: dy,
                        w: dw,
                        h: dh,
                        radius: concentric_radius(f64::from(st.config.theme.corner_radius) + 4.0, 2.0),
                        cfg: &st.config,
                        palette: &st.palette,
                        pointer: a.pointer,
                        elevated: true,
                    },
                );
            }
        });
    }
    root_overlay.set_child(Some(&glass_canvas));

    // Foreground interactive layout anchored over the single unified surface
    let fg_vbox = GtkBox::new(Orientation::Vertical, 0);
    fg_vbox.set_hexpand(true);
    fg_vbox.set_vexpand(true);
    root_overlay.add_overlay(&fg_vbox);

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
    fg_vbox.append(&bar_row);

    // In-place dropdown host inside the EXACT SAME layer-shell surface
    let dropdown_host = GtkBox::new(Orientation::Vertical, 0);
    dropdown_host.set_margin_top(6);
    dropdown_host.set_visible(false);
    dropdown_host.set_valign(Align::Start);
    fg_vbox.append(&dropdown_host);

    window.set_child(Some(&root_overlay));

    // Helper: recalculate Wayland input region so transparent desktop area passes 100% of clicks through
    let update_input_region = {
        let win_ref = window.clone();
        let st_ref = Rc::clone(&state);
        let anim_ref = Rc::clone(&anim);
        Rc::new(move || {
            let Some(surface) = win_ref.surface() else {
                return;
            };
            let st = st_ref.borrow();
            let a = anim_ref.borrow();
            let mon_w = win_ref.width().max(st.hypr.monitor_width).max(1280);
            let bar_total_h = st.config.bar.height + st.config.bar.margin_top + 6;
            let region = Region::create_rectangle(&RectangleInt::new(0, 0, mon_w, bar_total_h));

            let has_open_drop = st.active_dropdown != DropdownKind::None || a.dropdown_h.value > 4.0;
            let has_open_island = st.island_mode != IslandMode::Idle || a.island_h.value > f64::from(st.config.island.idle_height) + 4.0;

            if has_open_drop || has_open_island {
                // Capture full overlay while expanded so click-outside dismisses cleanly.
                let _ = region.union_rectangle(&RectangleInt::new(0, 0, mon_w, 700));
            }
            surface.set_input_region(Some(&region));
        })
    };

    // Track pointer for Liquid Glass subtle specular sheen
    {
        let anim_ref = Rc::clone(&anim);
        let canvas_ref = glass_canvas.clone();
        let st_ref = Rc::clone(&state);
        let motion = EventControllerMotion::new();
        motion.connect_motion(move |_, x, y| {
            if st_ref.borrow().config.glass.pointer_sheen {
                anim_ref.borrow_mut().pointer = Some((x, y));
                canvas_ref.queue_draw();
            }
        });
        let anim_leave = Rc::clone(&anim);
        let canvas_leave = glass_canvas.clone();
        let st_leave_ptr = Rc::clone(&state);
        let dh_leave = dropdown_host.clone();
        let upd_leave = Rc::clone(&update_input_region);
        motion.connect_leave(move |_| {
            anim_leave.borrow_mut().pointer = None;
            if matches!(st_leave_ptr.borrow().active_dropdown, DropdownKind::WorkspacePeek(_)) {
                st_leave_ptr.borrow_mut().active_dropdown = DropdownKind::None;
                anim_leave.borrow_mut().dropdown_h.snap(0.0);
                dh_leave.set_visible(false);
                upd_leave();
            }
            canvas_leave.queue_draw();
        });
        root_overlay.add_controller(motion);
    }

    // Dynamic Island capsule widget (lives in center_zone)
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
    let tick_active = Rc::new(Cell::new(false));

    // Demand-driven 60Hz VSync frame clock: runs only while springs move or spectrum is active,
    // returning ControlFlow::Break when settled for sub-1% idle CPU on UHD 620.
    let ensure_anim_tick: Rc<dyn Fn()> = {
        let active_flag = Rc::clone(&tick_active);
        let anim_ref = Rc::clone(&anim);
        let canvas_ref = glass_canvas.clone();
        let dh_ref = dropdown_host.clone();
        let st_ref = Rc::clone(&state);
        let upd_reg = Rc::clone(&update_input_region);
        let ctrl_ref = Rc::clone(&dropdown_controller);
        Rc::new(move || {
            if active_flag.get() {
                return;
            }
            active_flag.set(true);
            let active_in = Rc::clone(&active_flag);
            let anim_in = Rc::clone(&anim_ref);
            let canvas_in = canvas_ref.clone();
            let dh_in = dh_ref.clone();
            let st_in = Rc::clone(&st_ref);
            let upd_in = Rc::clone(&upd_reg);
            let ctrl_in = Rc::clone(&ctrl_ref);

            canvas_ref.add_tick_callback(move |_, clock| {
                let now_us = clock.frame_time();
                let mut a = anim_in.borrow_mut();
                let dt = a
                    .last_frame_us
                    .map(|prev| ((now_us - prev) as f64) / 1_000_000.0)
                    .unwrap_or(1.0 / 60.0);
                a.last_frame_us = Some(now_us);

                let moving_iw = a.island_w.step(dt);
                let moving_ih = a.island_h.step(dt);
                let moving_dh = a.dropdown_h.step(dt);
                let moving_da = a.dropdown_alpha.step(dt);

                // Cross-fade inner content after container expands past 52% so text never squishes mid-morph.
                if a.dropdown_target_h > 1.0 {
                    let progress = (a.dropdown_h.value / a.dropdown_target_h).clamp(0.0, 1.0);
                    let content_alpha = ((progress - 0.52) / 0.48).clamp(0.0, 1.0);
                    dh_in.set_opacity(content_alpha);
                } else {
                    dh_in.set_opacity(0.0);
                }

                let any_moving = moving_iw || moving_ih || moving_dh || moving_da;
                let keep_spectrum = st_in.borrow().should_run_spectrum();
                if !any_moving {
                    a.last_frame_us = None;
                }
                drop(a);

                if any_moving {
                    canvas_in.queue_draw();
                }
                if keep_spectrum {
                    ctrl_in.borrow().queue_spectrum_draw();
                }

                if any_moving || keep_spectrum {
                    glib::ControlFlow::Continue
                } else {
                    active_in.set(false);
                    upd_in();
                    glib::ControlFlow::Break
                }
            });
        })
    };

    let set_dropdown: Rc<dyn Fn(DropdownKind)> = {
        let st_ref = Rc::clone(&state);
        let anim_ref = Rc::clone(&anim);
        let dh_ref = dropdown_host.clone();
        let win_ref = window.clone();
        let canvas_ref = glass_canvas.clone();
        let upd_reg = Rc::clone(&update_input_region);
        let ctrl_ref = Rc::clone(&dropdown_controller);
        let open_settings = Rc::clone(&open_settings_cb);
        let start_tick = Rc::clone(&ensure_anim_tick);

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

            // Refresh dynamic data right before displaying interactive drawers
            if matches!(kind, DropdownKind::ControlCenter) {
                let net = aether_core::dbus::query_network_state();
                let bt = aether_core::dbus::query_bluetooth_state();
                let mut st = st_ref.borrow_mut();
                st.network = net;
                st.bluetooth = bt;
            } else if matches!(kind, DropdownKind::AudioMixer) {
                let aud = aether_core::audio::query_audio_state();
                st_ref.borrow_mut().audio = aud;
            }

            let (dw, dh, align_x, iw, ih, kb_mode) = {
                let st = st_ref.borrow();
                let idle_w = f64::from(st.config.island.idle_width);
                let idle_h = f64::from(st.config.island.idle_height);
                match kind {
                    DropdownKind::None => (520.0, 0.0, 0.5, idle_w, idle_h, KeyboardMode::None),
                    DropdownKind::Dashboard => (760.0, 440.0, 0.5, idle_w, idle_h, KeyboardMode::OnDemand),
                    DropdownKind::ControlCenter => (476.0, 520.0, 0.95, idle_w, idle_h, KeyboardMode::OnDemand),
                    DropdownKind::Calendar => (420.0, 390.0, 0.92, idle_w, idle_h, KeyboardMode::OnDemand),
                    DropdownKind::Notifications => (390.0, 440.0, 0.92, idle_w, idle_h, KeyboardMode::OnDemand),
                    DropdownKind::AudioMixer => (410.0, 420.0, 0.85, idle_w, idle_h, KeyboardMode::OnDemand),
                    DropdownKind::Clipboard => (480.0, 460.0, 0.5, idle_w, idle_h, KeyboardMode::Exclusive),
                    DropdownKind::ProcessMonitor => (520.0, 440.0, 0.78, idle_w, idle_h, KeyboardMode::Exclusive),
                    DropdownKind::IslandDeck => (480.0, 210.0, 0.5, 480.0, f64::from(st.config.bar.height) + 218.0, KeyboardMode::OnDemand),
                    DropdownKind::WorkspacePeek(_) => (320.0, 180.0, 0.08, idle_w, idle_h, KeyboardMode::None),
                }
            };

            {
                let mut a = anim_ref.borrow_mut();
                let st = st_ref.borrow();
                a.island_w
                    .set_tuning(st.config.island.spring_stiffness, st.config.island.spring_damping);
                a.island_h
                    .set_tuning(st.config.island.spring_stiffness, st.config.island.spring_damping);
                a.island_w.set_target(iw);
                a.island_h.set_target(ih);
                a.dropdown_target_w = dw;
                a.dropdown_target_h = dh;
                a.dropdown_align_x = align_x;
                a.dropdown_h.set_target(dh);
                a.dropdown_alpha
                    .set_target(if kind == DropdownKind::None { 0.0 } else { 1.0 });
            }

            while let Some(child) = dh_ref.first_child() {
                dh_ref.remove(&child);
            }

            if kind == DropdownKind::None {
                dh_ref.set_visible(false);
                win_ref.set_keyboard_mode(KeyboardMode::None);
            } else {
                let mh = st_ref.borrow().config.bar.margin_horizontal;
                dh_ref.set_size_request(dw as i32, dh as i32);
                if (align_x - 0.5).abs() < 0.05 {
                    dh_ref.set_halign(Align::Center);
                    dh_ref.set_margin_start(0);
                    dh_ref.set_margin_end(0);
                } else if align_x > 0.7 {
                    dh_ref.set_halign(Align::End);
                    dh_ref.set_margin_start(0);
                    dh_ref.set_margin_end(mh);
                } else {
                    dh_ref.set_halign(Align::Start);
                    dh_ref.set_margin_start(mh);
                    dh_ref.set_margin_end(0);
                }

                let close_self = {
                    let st_c = Rc::clone(&st_ref);
                    let anim_c = Rc::clone(&anim_ref);
                    let dh_c = dh_ref.clone();
                    let win_c = win_ref.clone();
                    let upd_c = Rc::clone(&upd_reg);
                    let tick_c = Rc::clone(&start_tick);
                    Rc::new(move || {
                        let (iw_idle, ih_idle) = {
                            let mut st = st_c.borrow_mut();
                            st.active_dropdown = DropdownKind::None;
                            st.island_mode = IslandMode::Idle;
                            st.sync_spectrum_lifecycle();
                            (
                                f64::from(st.config.island.idle_width),
                                f64::from(st.config.island.idle_height),
                            )
                        };
                        let mut a = anim_c.borrow_mut();
                        a.island_w.set_target(iw_idle);
                        a.island_h.set_target(ih_idle);
                        a.dropdown_h.set_target(0.0);
                        a.dropdown_alpha.set_target(0.0);
                        dh_c.set_visible(false);
                        win_c.set_keyboard_mode(KeyboardMode::None);
                        upd_c();
                        tick_c();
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
                dh_ref.set_opacity(0.0);
                dh_ref.set_visible(true);
                win_ref.set_keyboard_mode(kb_mode);
            }

            upd_reg();
            canvas_ref.queue_draw();
            start_tick();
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

    // Click outside active dropdown panel closes it smoothly
    {
        let st_ref = Rc::clone(&state);
        let anim_ref = Rc::clone(&anim);
        let win_ref = window.clone();
        let close_dd = Rc::clone(&close_dropdown);
        let click = GestureClick::new();
        click.connect_released(move |_, _, x, y| {
            let st = st_ref.borrow();
            if st.active_dropdown == DropdownKind::None && st.island_mode != IslandMode::Expanded {
                return;
            }
            let bar_bottom = f64::from(st.config.bar.height + st.config.bar.margin_top + 6);
            if y <= bar_bottom {
                return;
            }
            let wf = f64::from(win_ref.width().max(st.hypr.monitor_width));
            let a = anim_ref.borrow();
            let dw = a.dropdown_target_w;
            let dh = a.dropdown_target_h;
            let dx = if (a.dropdown_align_x - 0.5).abs() < 0.05 {
                (wf - dw) * 0.5
            } else if a.dropdown_align_x > 0.7 {
                wf - f64::from(st.config.bar.margin_horizontal) - dw
            } else {
                f64::from(st.config.bar.margin_horizontal)
            };
            let inside_drop =
                x >= dx && x <= dx + dw && y >= bar_bottom && y <= bar_bottom + dh + 16.0;
            drop(a);
            drop(st);
            if !inside_drop {
                close_dd();
            }
        });
        root_overlay.add_controller(click);
    }

    // Escape key closes any open dropdown smoothly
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

    // Dynamic Island interactions: hover peek + click expand
    {
        let toggle_dd = Rc::clone(&toggle_dropdown);
        let st_ref = Rc::clone(&state);
        island_btn.connect_clicked(move |_| {
            if st_ref.borrow().config.island.click_expand {
                toggle_dd(DropdownKind::IslandDeck);
            }
        });
    }
    {
        let motion = EventControllerMotion::new();
        let st_ref = Rc::clone(&state);
        let anim_ref = Rc::clone(&anim);
        let canvas_ref = glass_canvas.clone();
        let tick_enter = Rc::clone(&ensure_anim_tick);
        motion.connect_enter(move |_, _, _| {
            let mut st = st_ref.borrow_mut();
            if st.config.island.hover_peek && st.active_dropdown == DropdownKind::None {
                st.island_mode = IslandMode::HoverPeek;
                st.sync_spectrum_lifecycle();
                let target_w = f64::from(st.config.island.idle_width) + 56.0;
                let target_h = f64::from(st.config.island.idle_height) + 4.0;
                drop(st);
                let mut a = anim_ref.borrow_mut();
                a.island_w.set_target(target_w);
                a.island_h.set_target(target_h);
                drop(a);
                canvas_ref.queue_draw();
                tick_enter();
            }
        });
        let st_leave = Rc::clone(&state);
        let anim_leave = Rc::clone(&anim);
        let canvas_leave = glass_canvas.clone();
        let tick_leave = Rc::clone(&ensure_anim_tick);
        motion.connect_leave(move |_| {
            let mut st = st_leave.borrow_mut();
            if st.island_mode == IslandMode::HoverPeek && st.active_dropdown == DropdownKind::None {
                st.island_mode = IslandMode::Idle;
                st.sync_spectrum_lifecycle();
                let iw = f64::from(st.config.island.idle_width);
                let ih = f64::from(st.config.island.idle_height);
                drop(st);
                let mut a = anim_leave.borrow_mut();
                a.island_w.set_target(iw);
                a.island_h.set_target(ih);
                drop(a);
                canvas_leave.queue_draw();
                tick_leave();
            }
        });
        island_btn.add_controller(motion);
    }

    // Touchscreen edge swipe downward from Top Bar -> Dashboard / right side -> Control Center
    {
        let drag = GestureDrag::new();
        let st_ref = Rc::clone(&state);
        let set_dd = Rc::clone(&set_dropdown);
        let win_ref = window.clone();
        let start_x = Rc::new(Cell::new(0.0f64));
        let sx_b = Rc::clone(&start_x);
        drag.connect_drag_begin(move |_, x, _| {
            sx_b.set(x);
        });
        drag.connect_drag_end(move |_, dx, dy| {
            let st = st_ref.borrow();
            let wf = f64::from(win_ref.width().max(st.hypr.monitor_width));
            if dy > 36.0 {
                if start_x.get() > wf * 0.68 && st.config.input.edge_swipe_control {
                    drop(st);
                    set_dd(DropdownKind::ControlCenter);
                } else if st.config.input.edge_swipe_dashboard {
                    drop(st);
                    set_dd(DropdownKind::Dashboard);
                }
            } else if dx < -48.0 && start_x.get() > wf * 0.78 && st.config.input.edge_swipe_control
            {
                drop(st);
                set_dd(DropdownKind::ControlCenter);
            }
        });
        bar_row.add_controller(drag);
    }

    // Debounced scroll state for infinite glitch-free workspace creation (Critical Fix #4)
    let last_ws_scroll = Rc::new(RefCell::new(Instant::now() - Duration::from_secs(1)));

    // Rebuild Top Bar zones from live state (called on Hyprland events, clock tick, audio/battery/config updates)
    let rebuild_ui: Rc<dyn Fn()> = {
        let st_ref = Rc::clone(&state);
        let win_ref = window.clone();
        let bar_ref = bar_row.clone();
        let left_ref = left_zone.clone();
        let right_ref = right_zone.clone();
        let canvas_ref = glass_canvas.clone();
        let island_title_ref = island_title.clone();
        let island_badge_ref = island_badge.clone();
        let island_rec_ref = island_rec.clone();
        let toggle_dd = Rc::clone(&toggle_dropdown);
        let set_dd = Rc::clone(&set_dropdown);
        let open_launcher = Rc::clone(&open_launcher_cb);
        let last_scroll = Rc::clone(&last_ws_scroll);
        let upd_reg = Rc::clone(&update_input_region);
        let ctrl_ref = Rc::clone(&dropdown_controller);

        Rc::new(move || {
            let st = st_ref.borrow();
            let bar_h = st.config.bar.height;
            let mt = if st.config.bar.style == "docked" {
                0
            } else {
                st.config.bar.margin_top
            };
            let mh = if st.config.bar.style == "docked" {
                8
            } else {
                st.config.bar.margin_horizontal + 8
            };
            win_ref.set_exclusive_zone(bar_h + mt);
            bar_ref.set_height_request(bar_h);
            bar_ref.set_margin_top(mt);
            bar_ref.set_margin_start(mh);
            bar_ref.set_margin_end(mh);

            // Update Dynamic Island center pill text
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
                let tag = if m.status == "Playing" { "PLAY" } else { "PAUSED" };
                island_badge_ref.set_text(tag);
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

            let left_mods = st.config.bar.left_modules.clone();
            let right_mods = st.config.bar.right_modules.clone();
            let hidden = st.config.bar.hidden_modules.clone();
            drop(st);

            clear_box(&left_ref);
            for module in left_mods {
                if hidden.contains(&module) {
                    continue;
                }
                if let Some(w) = build_bar_module(
                    &module,
                    Rc::clone(&st_ref),
                    Rc::clone(&toggle_dd),
                    Rc::clone(&set_dd),
                    Rc::clone(&open_launcher),
                    Rc::clone(&last_scroll),
                ) {
                    left_ref.append(&w);
                }
            }

            clear_box(&right_ref);
            for module in right_mods {
                if hidden.contains(&module) {
                    continue;
                }
                if let Some(w) = build_bar_module(
                    &module,
                    Rc::clone(&st_ref),
                    Rc::clone(&toggle_dd),
                    Rc::clone(&set_dd),
                    Rc::clone(&open_launcher),
                    Rc::clone(&last_scroll),
                ) {
                    right_ref.append(&w);
                }
            }

            ctrl_ref.borrow().queue_telemetry_draw();
            canvas_ref.queue_draw();
            upd_reg();
        })
    };

    window.connect_map({
        let upd = Rc::clone(&update_input_region);
        let reb = Rc::clone(&rebuild_ui);
        move |_| {
            reb();
            upd();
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

fn build_bar_module(
    name: &str,
    state: SharedState,
    toggle_dd: Rc<dyn Fn(DropdownKind)>,
    set_dd: Rc<dyn Fn(DropdownKind)>,
    open_launcher: ActionSlot,
    last_ws_scroll: Rc<RefCell<Instant>>,
) -> Option<gtk4::Widget> {
    let st = state.borrow();
    match name {
        "launcher" => {
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let mark = DrawingArea::new();
            mark.set_content_width(18);
            mark.set_content_height(18);
            let pal = st.palette.clone();
            mark.set_draw_func(move |_, cr, w, h| {
                draw_aether_mark(cr, f64::from(w), f64::from(h), &pal);
            });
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
            container.add_css_class("aether-ws-container");
            let ws_cfg = st.config.workspaces.clone();
            let pal = st.palette.clone();

            for ws in &st.hypr.workspaces {
                let ws_id = ws.id;
                let active = ws.active;
                let btn = Button::new();
                btn.add_css_class(if active {
                    "aether-ws-pill-active"
                } else {
                    "aether-ws-pill"
                });

                let row = GtkBox::new(Orientation::Horizontal, 4);
                row.set_valign(Align::Center);
                match ws_cfg.pill_geometry.as_str() {
                    "dot" => {
                        let dot = Label::new(Some(if active { "●" } else { "○" }));
                        row.append(&dot);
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
                    let _ = focus_workspace(&ws_id.to_string());
                });

                if ws_cfg.hover_window_peek && !ws.windows.is_empty() {
                    let motion = EventControllerMotion::new();
                    let set_dd_h = Rc::clone(&set_dd);
                    let st_h = Rc::clone(&state);
                    motion.connect_enter(move |_, _, _| {
                        if st_h.borrow().active_dropdown == DropdownKind::None {
                            set_dd_h(DropdownKind::WorkspacePeek(ws_id));
                        }
                    });
                    btn.add_controller(motion);
                }

                container.append(&btn);
            }

            // Debounced dynamic workspace scrolling (r+1 / r-1)
            if ws_cfg.infinite_scroll {
                let scroll = EventControllerScroll::new(
                    EventControllerScrollFlags::VERTICAL | EventControllerScrollFlags::DISCRETE,
                );
                let debounce_ms = ws_cfg.scroll_debounce_ms.max(40);
                let invert = ws_cfg.invert_scroll;
                scroll.connect_scroll(move |_, _dx, dy| {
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
                    let _ = focus_workspace(target);
                    glib::Propagation::Stop
                });
                container.add_controller(scroll);
            }

            Some(container.upcast())
        }
        "active-window" => {
            let title = if st.hypr.active_window_class.is_empty() {
                "Desktop".to_string()
            } else {
                st.hypr.active_window_class.clone()
            };
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let lbl = Label::new(Some(&title));
            lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            lbl.set_max_width_chars(20);
            btn.set_child(Some(&lbl));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Dashboard));
            Some(btn.upcast())
        }
        "zoom-hud" => {
            if !st.config.display_zoom.show_hud_pill || st.zoom_factor <= 1.02 {
                return None;
            }
            let btn = Button::with_label(&format!("{:.2}x", st.zoom_factor));
            btn.add_css_class("aether-badge");
            btn.add_css_class("aether-mono");
            btn.set_tooltip_text(Some("Click to reset display zoom"));
            let st_z = Rc::clone(&state);
            btn.connect_clicked(move |_| {
                let _ = aether_core::hyprland::set_cursor_zoom(1.0);
                st_z.borrow_mut().zoom_factor = 1.0;
            });
            Some(btn.upcast())
        }
        "telemetry" => {
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let lbl = Label::new(Some(&format!(
                "CPU {:2.0}%  RAM {:2.0}%",
                st.telemetry.cpu_percent, st.telemetry.ram_percent
            )));
            lbl.add_css_class("aether-mono");
            lbl.add_css_class("aether-secondary");
            btn.set_child(Some(&lbl));
            btn.set_tooltip_text(Some("Open Process Monitor"));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ProcessMonitor));
            Some(btn.upcast())
        }
        "audio" => {
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let row = GtkBox::new(Orientation::Horizontal, 5);
            row.set_valign(Align::Center);
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            let vol = st.audio.output_volume;
            let muted = st.audio.output_muted;
            let stroke = st.config.icons.stroke_weight;
            let pal = st.palette.clone();
            icon.set_draw_func(move |_, cr, w, h| {
                draw_volume_icon(cr, f64::from(w), f64::from(h), vol, muted, stroke, &pal);
            });
            let lbl = Label::new(Some(&format!("{:.0}%", vol)));
            lbl.add_css_class("aether-mono");
            lbl.add_css_class("aether-secondary");
            row.append(&icon);
            row.append(&lbl);
            btn.set_child(Some(&row));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::AudioMixer));
            Some(btn.upcast())
        }
        "network" => {
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            let enabled = st.network.wifi_enabled;
            let signal = st.network.signal;
            let stroke = st.config.icons.stroke_weight;
            let pal = st.palette.clone();
            icon.set_draw_func(move |_, cr, w, h| {
                draw_wifi_icon(cr, f64::from(w), f64::from(h), enabled, signal, stroke, &pal);
            });
            btn.set_child(Some(&icon));
            btn.set_tooltip_text(Some(if st.network.connected_ssid.is_empty() {
                "Network"
            } else {
                st.network.connected_ssid.as_str()
            }));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ControlCenter));
            Some(btn.upcast())
        }
        "battery" => {
            if !st.battery.present {
                return None;
            }
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let row = GtkBox::new(Orientation::Horizontal, 6);
            row.set_valign(Align::Center);

            let style = st.config.icons.battery_style.clone();
            let icon = DrawingArea::new();
            icon.set_content_width(if style == "ring" { 20 } else { 28 });
            icon.set_content_height(18);
            let pct = st.battery.percent;
            let charging = st.battery.charging;
            let stroke = st.config.icons.stroke_weight;
            let pal = st.palette.clone();
            let style_draw = style.clone();
            icon.set_draw_func(move |_, cr, w, h| {
                draw_battery_icon(
                    cr,
                    (f64::from(w), f64::from(h)),
                    pct,
                    charging,
                    &style_draw,
                    stroke,
                    &pal,
                );
            });
            row.append(&icon);

            if st.config.icons.show_battery_percent && style != "percentage-inside" {
                let lbl = Label::new(Some(&format!("{:.0}%", pct)));
                lbl.add_css_class("aether-mono");
                lbl.add_css_class("aether-secondary");
                row.append(&lbl);
            }

            btn.set_child(Some(&row));
            btn.set_tooltip_text(Some(&format!(
                "Battery {:.0}% ({:.1}W | Health {:.0}%)",
                st.battery.percent, st.battery.power_watts, st.battery.health_percent
            )));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Dashboard));
            Some(btn.upcast())
        }
        "notifications" => {
            let btn = Button::new();
            btn.add_css_class("aether-bar-pill");
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            let unread = st.notifications.len();
            let dnd = st.config.control_center.dnd_enabled;
            let stroke = st.config.icons.stroke_weight;
            let pal = st.palette.clone();
            icon.set_draw_func(move |_, cr, w, h| {
                draw_bell_icon(cr, f64::from(w), f64::from(h), unread, dnd, stroke, &pal);
            });
            btn.set_child(Some(&icon));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Notifications));
            Some(btn.upcast())
        }
        "clock" => {
            let fmt = if st.config.lockscreen.format_24h {
                "%a %d %b  %H:%M"
            } else {
                "%a %d %b  %I:%M %p"
            };
            let btn = Button::with_label(&Local::now().format(fmt).to_string());
            btn.add_css_class("aether-bar-pill");
            btn.add_css_class("aether-tnum");
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::Calendar));
            Some(btn.upcast())
        }
        "control-trigger" => {
            let btn = Button::new();
            btn.add_css_class(if st.active_dropdown == DropdownKind::ControlCenter {
                "aether-bar-pill-active"
            } else {
                "aether-bar-pill"
            });
            let icon = DrawingArea::new();
            icon.set_content_width(18);
            icon.set_content_height(18);
            let active = st.active_dropdown == DropdownKind::ControlCenter;
            let stroke = st.config.icons.stroke_weight;
            let pal = st.palette.clone();
            icon.set_draw_func(move |_, cr, w, h| {
                draw_control_sliders_icon(cr, f64::from(w), f64::from(h), active, stroke, &pal);
            });
            btn.set_child(Some(&icon));
            btn.set_tooltip_text(Some("Control Center (SUPER+C)"));
            btn.connect_clicked(move |_| toggle_dd(DropdownKind::ControlCenter));
            Some(btn.upcast())
        }
        _ => None,
    }
}
