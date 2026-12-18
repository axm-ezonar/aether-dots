use aether_core::dbus::DesktopNotification;
use aether_core::hyprland::{
    exec_cmd, focus_window, focus_workspace, move_window_to_workspace, parse_keybinds,
};
use aether_core::spawn_bg;
use aether_core::system::{
    PickedColor, TECHNICAL_SYMBOLS, copy_clip_entry, copy_text, eval_math_expr, list_clipboard,
    load_color_history, record_app_launch, scan_desktop_apps, search_files_fd,
};
use aether_ui::glass::{GlassRenderParams, draw_liquid_glass_panel};
use aether_ui::icons::draw_app_badge_dot;
use chrono::Local;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, Box as GtkBox, Button, DrawingArea, Entry, EventControllerMotion, FlowBox,
    Image, Label, Orientation, Overlay, PasswordEntry, ProgressBar, ScrolledWindow, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use gtk4_session_lock::Instance as SessionLockInstance;
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use crate::state::{ActionSlot, SharedState};

pub struct DockHandle {
    pub rebuild: Rc<dyn Fn()>,
}

pub fn build_dock(app: &Application, state: SharedState) -> DockHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");
    window.init_layer_shell();
    window.set_namespace(Some("aether-dock"));
    window.set_layer(Layer::Top);
    window.set_keyboard_mode(KeyboardMode::None);

    // Thin transparent edge trigger strip that reveals the Dock in auto-hide / smart-dodge modes.
    let trigger = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    trigger.add_css_class("aether-transparent");
    trigger.init_layer_shell();
    trigger.set_namespace(Some("aether-widgets"));
    trigger.set_layer(Layer::Top);
    trigger.set_keyboard_mode(KeyboardMode::None);
    let trigger_area = DrawingArea::new();
    trigger_area.set_content_width(440);
    trigger_area.set_content_height(6);
    trigger.set_default_size(440, 6);
    trigger.set_child(Some(&trigger_area));

    let hovered = Rc::new(std::cell::Cell::new(false));
    let hide_seq = Rc::new(std::cell::Cell::new(0u64));

    let overlay = Overlay::new();
    let bg = DrawingArea::new();
    bg.set_hexpand(true);
    bg.set_vexpand(true);
    {
        let st_c = Rc::clone(&state);
        bg.set_draw_func(move |_, cr, w, h| {
            let st = st_c.borrow();
            if !st.config.dock.glass_backdrop {
                return;
            }
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: 1.0,
                    y: 1.0,
                    w: f64::from(w) - 2.0,
                    h: f64::from(h) - 2.0,
                    radius: f64::from(st.config.theme.corner_radius),
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: false,
                },
            );
        });
    }
    overlay.set_child(Some(&bg));

    let items_box = GtkBox::new(Orientation::Horizontal, 8);
    items_box.set_margin_top(6);
    items_box.set_margin_bottom(6);
    items_box.set_margin_start(12);
    items_box.set_margin_end(12);
    overlay.add_overlay(&items_box);
    overlay.set_measure_overlay(&items_box, true);
    window.set_default_size(1, 1);
    window.set_child(Some(&overlay));

    let last_dock_sig = Rc::new(RefCell::new(String::new()));

    let compute_should_show = {
        let st_ref = Rc::clone(&state);
        let hov = Rc::clone(&hovered);
        Rc::new(move || -> bool {
            let st = st_ref.borrow();
            if !st.config.dock.enabled {
                return false;
            }
            if st.focus_mode && st.config.power.focus_mode_hide_dock {
                return false;
            }
            if st.hypr.has_fullscreen {
                return false;
            }
            match st.config.dock.visibility.as_str() {
                "always" => true,
                "smart-dodge" => {
                    let active_has_windows = st
                        .hypr
                        .workspaces
                        .iter()
                        .find(|w| w.active)
                        .map(|w| !w.windows.is_empty())
                        .unwrap_or(false);
                    !active_has_windows || hov.get()
                }
                // "auto-hide": stays completely hidden unless pointer/touch hits the bottom edge trigger.
                _ => hov.get(),
            }
        })
    };

    // Hovering/touching the 6px screen edge trigger reveals the Dock cleanly
    {
        let motion = EventControllerMotion::new();
        let hov = Rc::clone(&hovered);
        let seq = Rc::clone(&hide_seq);
        let win_c = window.clone();
        let show_fn = Rc::clone(&compute_should_show);
        motion.connect_enter(move |_, _, _| {
            seq.set(seq.get().wrapping_add(1));
            hov.set(true);
            if show_fn() {
                win_c.present();
            }
        });
        trigger.add_controller(motion);
    }

    // Leaving the Dock hides it cleanly after 450ms when in auto-hide or smart-dodge mode
    {
        let motion = EventControllerMotion::new();
        let hov_e = Rc::clone(&hovered);
        let seq_e = Rc::clone(&hide_seq);
        motion.connect_enter(move |_, _, _| {
            seq_e.set(seq_e.get().wrapping_add(1));
            hov_e.set(true);
        });
        let hov_l = Rc::clone(&hovered);
        let seq_l = Rc::clone(&hide_seq);
        let win_l = window.clone();
        let show_l = Rc::clone(&compute_should_show);
        motion.connect_leave(move |_| {
            let token = seq_l.get().wrapping_add(1);
            seq_l.set(token);
            let hov_t = Rc::clone(&hov_l);
            let seq_t = Rc::clone(&seq_l);
            let win_t = win_l.clone();
            let show_t = Rc::clone(&show_l);
            glib::timeout_add_local_once(std::time::Duration::from_millis(450), move || {
                if seq_t.get() == token {
                    hov_t.set(false);
                    if !show_t() {
                        win_t.set_visible(false);
                    }
                }
            });
        });
        window.add_controller(motion);
    }

    let rebuild: Rc<dyn Fn()> = {
        let win_ref = window.clone();
        let trig_ref = trigger.clone();
        let trig_area = trigger_area.clone();
        let box_ref = items_box.clone();
        let bg_ref = bg.clone();
        let st_ref = Rc::clone(&state);
        let show_fn = Rc::clone(&compute_should_show);
        let sig_ref = Rc::clone(&last_dock_sig);
        Rc::new(move || {
            let st = st_ref.borrow();
            let dock = st.config.dock.clone();
            let focus_hide = st.focus_mode && st.config.power.focus_mode_hide_dock;
            let trigger_needed = dock.enabled && !focus_hide && dock.visibility != "always";

            let is_bottom = dock.position == "bottom";
            let is_left = dock.position == "left";
            let is_right = dock.position == "right";

            for w in [&win_ref, &trig_ref] {
                w.set_anchor(Edge::Bottom, is_bottom);
                w.set_anchor(Edge::Left, is_left);
                w.set_anchor(Edge::Right, is_right);
                w.set_anchor(Edge::Top, false);
            }
            win_ref.set_margin(Edge::Bottom, 8);
            win_ref.set_margin(Edge::Left, 8);
            win_ref.set_margin(Edge::Right, 8);

            if is_bottom {
                trig_area.set_content_width(440);
                trig_area.set_content_height(6);
            } else {
                trig_area.set_content_width(6);
                trig_area.set_content_height(320);
            }
            trig_ref.set_visible(trigger_needed);

            let visible = show_fn();
            win_ref.set_exclusive_zone(if dock.visibility == "always" && visible {
                dock.icon_size + 24
            } else {
                0
            });

            let sig = format!(
                "{}|{}|{}|{:?}|{:?}|{}",
                dock.position,
                dock.icon_size,
                dock.spacing,
                dock.pinned_apps,
                st.hypr.all_windows.iter().map(|w| (&w.class, &w.address)).collect::<Vec<_>>(),
                st.theme_revision
            );
            let need_items = *sig_ref.borrow() != sig;
            let all_wins = st.hypr.all_windows.clone();
            drop(st);

            if need_items {
                *sig_ref.borrow_mut() = sig;
                box_ref.set_orientation(if is_bottom {
                    Orientation::Horizontal
                } else {
                    Orientation::Vertical
                });
                box_ref.set_spacing(dock.spacing);

                while let Some(ch) = box_ref.first_child() {
                    box_ref.remove(&ch);
                }

                let mut entries: Vec<(String, bool, Option<String>)> = Vec::new();
                for pin in &dock.pinned_apps {
                    let running = all_wins
                        .iter()
                        .find(|w| w.class.to_ascii_lowercase().contains(&pin.to_ascii_lowercase()));
                    entries.push((
                        pin.clone(),
                        running.is_some(),
                        running.map(|w| w.address.clone()),
                    ));
                }
                for win in &all_wins {
                    let lc = win.class.to_ascii_lowercase();
                    if !lc.is_empty()
                        && !entries
                            .iter()
                            .any(|(name, _, _)| lc.contains(&name.to_ascii_lowercase()))
                    {
                        entries.push((win.class.clone(), true, Some(win.address.clone())));
                    }
                }

                for (app_name, is_running, addr) in entries.into_iter().take(12) {
                    let btn = Button::new();
                    btn.add_css_class("aether-dock-item");
                    btn.set_tooltip_text(Some(&app_name));

                    let col = GtkBox::new(Orientation::Vertical, 3);
                    col.set_halign(Align::Center);
                    let icon_name = resolve_dock_icon_name(&app_name);
                    let img = Image::from_icon_name(&icon_name);
                    img.set_pixel_size(dock.icon_size);
                    col.append(&img);

                    let dot = GtkBox::new(Orientation::Horizontal, 0);
                    dot.set_halign(Align::Center);
                    dot.set_size_request(5, 5);
                    if is_running {
                        dot.add_css_class("aether-dock-dot");
                    }
                    col.append(&dot);
                    btn.set_child(Some(&col));

                    let cmd_name = app_name.clone();
                    btn.connect_clicked(move |_| {
                        let a_opt = addr.clone();
                        let c = cmd_name.clone();
                        spawn_bg(move || {
                            if let Some(ref a) = a_opt {
                                let _ = focus_window(a);
                            } else {
                                let _ = exec_cmd(&c);
                            }
                        });
                    });
                    box_ref.append(&btn);
                }
            }

            if visible {
                win_ref.present();
            } else {
                win_ref.set_visible(false);
            }
            bg_ref.queue_draw();
        })
    };

    rebuild();
    DockHandle { rebuild }
}

fn resolve_dock_icon_name(app_name: &str) -> String {
    let lc = app_name.to_ascii_lowercase();
    let candidates: Vec<&str> = match lc.as_str() {
        "kitty" | "ghostty" | "alacritty" | "foot" => vec![lc.as_str(), "utilities-terminal"],
        "thunar" | "nautilus" | "dolphin" => vec![lc.as_str(), "system-file-manager"],
        "firefox" | "brave-origin" | "brave" | "chromium" => vec![lc.as_str(), "web-browser"],
        "code" | "antigravity" => vec![lc.as_str(), "accessories-text-editor", "applications-development"],
        "spotify" => vec!["spotify-client", "spotify", "multimedia-audio-player"],
        _ => vec![lc.as_str(), "application-x-executable"],
    };
    if let Some(display) = gdk4::Display::default() {
        let theme = gtk4::IconTheme::for_display(&display);
        for name in &candidates {
            if theme.has_icon(name) {
                return (*name).to_string();
            }
        }
    }
    "application-x-executable".to_string()
}

pub struct LauncherHandle {
    pub toggle: Rc<dyn Fn()>,
}

pub fn build_launcher(app: &Application, state: SharedState) -> LauncherHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");
    window.init_layer_shell();
    window.set_namespace(Some("aether-launcher"));
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_margin(Edge::Top, 92);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    let panel = GtkBox::new(Orientation::Vertical, 10);
    panel.add_css_class("aether-panel-surface");
    panel.set_size_request(state.borrow().config.launcher.width, 460);

    let entry = Entry::new();
    entry.set_placeholder_text(Some(
        "Search apps | =calc | >shell | @window | /file | !clip | :symbol",
    ));
    panel.append(&entry);

    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    let results_box = GtkBox::new(Orientation::Vertical, 6);
    scroller.set_child(Some(&results_box));
    panel.append(&scroller);
    window.set_child(Some(&panel));

    let apps_cache = Rc::new(RefCell::new(scan_desktop_apps()));
    let top_action: ActionSlot = Rc::new(RefCell::new(None));

    let populate: Rc<dyn Fn(String)> = {
        let res_box = results_box.clone();
        let apps_ref = Rc::clone(&apps_cache);
        let st_ref = Rc::clone(&state);
        let win_ref = window.clone();
        let top_act = Rc::clone(&top_action);
        Rc::new(move |raw: String| {
            while let Some(ch) = res_box.first_child() {
                res_box.remove(&ch);
            }
            *top_act.borrow_mut() = None;
            let trimmed = raw.trim();
            let max_res = st_ref.borrow().config.launcher.max_results;
            let lcfg = st_ref.borrow().config.launcher.clone();

            let add_row = |label: &str, sub: &str, action: Rc<dyn Fn()>| {
                let btn = Button::new();
                btn.add_css_class("aether-card");
                let row = GtkBox::new(Orientation::Vertical, 2);
                let l = Label::new(Some(label));
                l.set_halign(Align::Start);
                l.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                row.append(&l);
                if !sub.is_empty() {
                    let s = Label::new(Some(sub));
                    s.set_halign(Align::Start);
                    s.add_css_class("aether-muted");
                    s.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                    row.append(&s);
                }
                btn.set_child(Some(&row));
                let act_c = Rc::clone(&action);
                btn.connect_clicked(move |_| act_c());
                if top_act.borrow().is_none() {
                    let act_top = Rc::clone(&action);
                    *top_act.borrow_mut() = Some(Box::new(move || act_top()));
                }
                res_box.append(&btn);
            };

            if let Some(expr) = trimmed.strip_prefix('=')
                && lcfg.enable_calc
            {
                if let Some(val) = eval_math_expr(expr) {
                    let formatted = if (val.fract()).abs() < 1e-9 {
                        format!("{}", val.round() as i64)
                    } else {
                        format!("{val:.6}")
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_string()
                    };
                    let cp = formatted.clone();
                    let w = win_ref.clone();
                    add_row(
                        &format!("= {formatted}"),
                        "Press Enter to copy result",
                        Rc::new(move || {
                            copy_text(&cp);
                            w.set_visible(false);
                        }),
                    );
                }
                return;
            }

            if let Some(cmd) = trimmed.strip_prefix('>')
                && lcfg.enable_shell
                && !cmd.trim().is_empty()
            {
                let cmd_s = cmd.trim().to_string();
                let w = win_ref.clone();
                add_row(
                    &format!("Run: {cmd_s}"),
                    "Execute via Hyprland session",
                    Rc::new(move || {
                        let _ = exec_cmd(&cmd_s);
                        w.set_visible(false);
                    }),
                );
                return;
            }

            if let Some(wq) = trimmed.strip_prefix('@')
                && lcfg.enable_windows
            {
                let q = wq.trim().to_ascii_lowercase();
                let wins = st_ref.borrow().hypr.all_windows.clone();
                for win in wins
                    .into_iter()
                    .filter(|w| {
                        q.is_empty()
                            || w.title.to_ascii_lowercase().contains(&q)
                            || w.class.to_ascii_lowercase().contains(&q)
                    })
                    .take(max_res)
                {
                    let addr = win.address.clone();
                    let w = win_ref.clone();
                    add_row(
                        &win.title,
                        &format!("{}  ·  Workspace {}", win.class, win.workspace_id),
                        Rc::new(move || {
                            let _ = focus_window(&addr);
                            w.set_visible(false);
                        }),
                    );
                }
                return;
            }

            if let Some(fq) = trimmed.strip_prefix('/')
                && lcfg.enable_files
            {
                for path in search_files_fd(fq, max_res) {
                    let p = path.clone();
                    let w = win_ref.clone();
                    add_row(
                        &path,
                        "Open with xdg-open",
                        Rc::new(move || {
                            let _ = exec_cmd(&format!("xdg-open \"{}\"", p.replace('"', "\\\"")));
                            w.set_visible(false);
                        }),
                    );
                }
                return;
            }

            if let Some(cq) = trimmed.strip_prefix('!')
                && lcfg.enable_clipboard
            {
                let q = cq.trim().to_ascii_lowercase();
                for clip in list_clipboard(30)
                    .into_iter()
                    .filter(|c| q.is_empty() || c.preview.to_ascii_lowercase().contains(&q))
                    .take(max_res)
                {
                    let line = clip.raw_line.clone();
                    let w = win_ref.clone();
                    add_row(
                        &clip.preview,
                        "Copy clipboard entry",
                        Rc::new(move || {
                            copy_clip_entry(&line);
                            w.set_visible(false);
                        }),
                    );
                }
                return;
            }

            if let Some(sq) = trimmed.strip_prefix(':')
                && lcfg.enable_symbols
            {
                let q = sq.trim().to_ascii_lowercase();
                for (sym, desc) in TECHNICAL_SYMBOLS
                    .iter()
                    .filter(|(s, d)| {
                        q.is_empty()
                            || s.contains(&q)
                            || d.to_ascii_lowercase().contains(&q)
                    })
                    .take(max_res)
                {
                    let sym_s = (*sym).to_string();
                    let w = win_ref.clone();
                    add_row(
                        &format!("{sym}   {desc}"),
                        "Copy symbol to clipboard",
                        Rc::new(move || {
                            copy_text(&sym_s);
                            w.set_visible(false);
                        }),
                    );
                }
                return;
            }

            // Default fuzzy application search with frequency ranking
            let q = trimmed.to_ascii_lowercase();
            let apps = apps_ref.borrow();
            let mut scored: Vec<(i32, usize)> = Vec::new();
            for (i, app_item) in apps.iter().enumerate() {
                if q.is_empty() {
                    scored.push((app_item.launch_count as i32 * 10, i));
                } else {
                    let nl = app_item.name.to_ascii_lowercase();
                    let cl = app_item.comment.to_ascii_lowercase();
                    if nl.starts_with(&q) {
                        scored.push((1000 + app_item.launch_count as i32 * 10, i));
                    } else if nl.contains(&q) {
                        scored.push((600 + app_item.launch_count as i32 * 10, i));
                    } else if cl.contains(&q) {
                        scored.push((300 + app_item.launch_count as i32 * 5, i));
                    }
                }
            }
            scored.sort_by_key(|a| std::cmp::Reverse(a.0));

            for (_, idx) in scored.into_iter().take(max_res) {
                let app_item = &apps[idx];
                let exec_str = app_item.exec.clone();
                let id_str = app_item.id.clone();
                let w = win_ref.clone();
                add_row(
                    &app_item.name,
                    &app_item.comment,
                    Rc::new(move || {
                        record_app_launch(&id_str);
                        let _ = exec_cmd(&exec_str);
                        w.set_visible(false);
                    }),
                );
            }
        })
    };

    {
        let pop = Rc::clone(&populate);
        entry.connect_changed(move |e| pop(e.text().to_string()));
    }
    {
        let top = Rc::clone(&top_action);
        entry.connect_activate(move |_| {
            if let Some(ref cb) = *top.borrow() {
                cb();
            }
        });
    }
    {
        let key_ctl = gtk4::EventControllerKey::new();
        let w = window.clone();
        key_ctl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk4::Key::Escape {
                w.set_visible(false);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(key_ctl);
    }

    let toggle: Rc<dyn Fn()> = {
        let win_ref = window.clone();
        let panel_ref = panel.clone();
        let entry_ref = entry.clone();
        let pop = Rc::clone(&populate);
        let apps_ref = Rc::clone(&apps_cache);
        let st_ref = Rc::clone(&state);
        Rc::new(move || {
            if win_ref.is_visible() {
                win_ref.set_visible(false);
            } else {
                *apps_ref.borrow_mut() = scan_desktop_apps();
                panel_ref.set_size_request(st_ref.borrow().config.launcher.width, 460);
                entry_ref.set_text("");
                pop(String::new());
                win_ref.present();
                entry_ref.grab_focus();
            }
        })
    };

    LauncherHandle { toggle }
}

pub struct OverviewHandle {
    pub toggle: Rc<dyn Fn()>,
}

pub fn build_overview(app: &Application, state: SharedState) -> OverviewHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");
    window.init_layer_shell();
    window.set_namespace(Some("aether-overview"));
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_margin(Edge::Top, 72);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    let panel = GtkBox::new(Orientation::Vertical, 12);
    panel.add_css_class("aether-panel-surface");
    panel.set_size_request(1120, 560);

    let header = GtkBox::new(Orientation::Horizontal, 10);
    let title = Label::new(Some("Workspace Overview"));
    title.add_css_class("aether-title");
    let search = Entry::new();
    search.set_placeholder_text(Some("Filter windows across all workspaces..."));
    search.set_hexpand(true);
    let close_btn = Button::with_label("Close");
    close_btn.add_css_class("aether-btn");
    {
        let w = window.clone();
        close_btn.connect_clicked(move |_| w.set_visible(false));
    }
    header.append(&title);
    header.append(&search);
    header.append(&close_btn);
    panel.append(&header);

    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    let flow = FlowBox::new();
    flow.set_max_children_per_line(3);
    flow.set_min_children_per_line(2);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_selection_mode(gtk4::SelectionMode::None);
    scroller.set_child(Some(&flow));
    panel.append(&scroller);
    window.set_child(Some(&panel));

    let populate: Rc<dyn Fn(String)> = {
        let flow_ref = flow.clone();
        let st_ref = Rc::clone(&state);
        let win_ref = window.clone();
        Rc::new(move |query: String| {
            while let Some(ch) = flow_ref.first_child() {
                flow_ref.remove(&ch);
            }
            let q = query.to_ascii_lowercase();
            let snap = aether_core::hyprland::query_snapshot(false);
            let pal = st_ref.borrow().palette.clone();

            for ws in snap.workspaces {
                let ws_id = ws.id;
                let matching: Vec<_> = ws
                    .windows
                    .into_iter()
                    .filter(|w| {
                        q.is_empty()
                            || w.title.to_ascii_lowercase().contains(&q)
                            || w.class.to_ascii_lowercase().contains(&q)
                    })
                    .collect();
                if !q.is_empty() && matching.is_empty() {
                    continue;
                }

                let card = GtkBox::new(Orientation::Vertical, 8);
                card.add_css_class("aether-card");
                card.set_size_request(330, 180);

                let ws_head = GtkBox::new(Orientation::Horizontal, 8);
                let ws_lbl = Label::new(Some(&format!(
                    "Workspace {ws_id}{}",
                    if ws.active { "  [Active]" } else { "" }
                )));
                ws_lbl.add_css_class("aether-title");
                ws_lbl.set_hexpand(true);
                ws_lbl.set_halign(Align::Start);
                let jump = Button::with_label("Jump");
                jump.add_css_class(if ws.active {
                    "aether-btn-accent"
                } else {
                    "aether-btn"
                });
                let w_j = win_ref.clone();
                jump.connect_clicked(move |_| {
                    let _ = focus_workspace(&ws_id.to_string());
                    w_j.set_visible(false);
                });
                ws_head.append(&ws_lbl);
                ws_head.append(&jump);
                card.append(&ws_head);

                if matching.is_empty() {
                    let empty = Label::new(Some("Empty workspace"));
                    empty.add_css_class("aether-muted");
                    empty.set_halign(Align::Start);
                    card.append(&empty);
                } else {
                    for win in matching.iter().take(5) {
                        let row = GtkBox::new(Orientation::Horizontal, 6);
                        let badge = DrawingArea::new();
                        badge.set_content_width(14);
                        badge.set_content_height(14);
                        let cls = win.class.clone();
                        let p_c = pal.clone();
                        badge.set_draw_func(move |_, cr, w, h| {
                            draw_app_badge_dot(cr, f64::from(w), f64::from(h), &cls, false, &p_c);
                        });
                        let focus_btn = Button::with_label(&format!("{} — {}", win.class, win.title));
                        focus_btn.add_css_class("aether-btn");
                        focus_btn.set_hexpand(true);
                        let addr = win.address.clone();
                        let w_f = win_ref.clone();
                        focus_btn.connect_clicked(move |_| {
                            let _ = focus_window(&addr);
                            w_f.set_visible(false);
                        });

                        let move_next = Button::with_label("->");
                        move_next.add_css_class("aether-btn");
                        move_next.set_tooltip_text(Some("Move window to next workspace"));
                        let addr_m = win.address.clone();
                        let next_ws = ws_id + 1;
                        move_next.connect_clicked(move |_| {
                            let _ = move_window_to_workspace(&addr_m, next_ws);
                        });

                        row.append(&badge);
                        row.append(&focus_btn);
                        row.append(&move_next);
                        card.append(&row);
                    }
                }
                flow_ref.insert(&card, -1);
            }
        })
    };

    {
        let pop = Rc::clone(&populate);
        search.connect_changed(move |e| pop(e.text().to_string()));
    }
    {
        let key_ctl = gtk4::EventControllerKey::new();
        let w = window.clone();
        key_ctl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk4::Key::Escape {
                w.set_visible(false);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(key_ctl);
    }

    let toggle: Rc<dyn Fn()> = {
        let win_ref = window.clone();
        let search_ref = search.clone();
        let pop = Rc::clone(&populate);
        Rc::new(move || {
            if win_ref.is_visible() {
                win_ref.set_visible(false);
            } else {
                search_ref.set_text("");
                pop(String::new());
                win_ref.present();
                search_ref.grab_focus();
            }
        })
    };
    OverviewHandle { toggle }
}

pub struct KeybindsHandle {
    pub toggle: Rc<dyn Fn()>,
}

pub fn build_keybinds_overlay(app: &Application) -> KeybindsHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");
    window.init_layer_shell();
    window.set_namespace(Some("aether-keybinds"));
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_margin(Edge::Top, 80);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    let panel = GtkBox::new(Orientation::Vertical, 10);
    panel.add_css_class("aether-panel-surface");
    panel.set_size_request(740, 520);

    let head = GtkBox::new(Orientation::Horizontal, 8);
    let title = Label::new(Some("Keybind Cheat Sheet"));
    title.add_css_class("aether-title");
    let search = Entry::new();
    search.set_placeholder_text(Some("Search shortcuts or actions..."));
    search.set_hexpand(true);
    let close = Button::with_label("Close");
    close.add_css_class("aether-btn");
    {
        let w = window.clone();
        close.connect_clicked(move |_| w.set_visible(false));
    }
    head.append(&title);
    head.append(&search);
    head.append(&close);
    panel.append(&head);

    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    let list = GtkBox::new(Orientation::Vertical, 6);
    scroller.set_child(Some(&list));
    panel.append(&scroller);
    window.set_child(Some(&panel));

    let populate: Rc<dyn Fn(String)> = {
        let list_c = list.clone();
        Rc::new(move |query: String| {
            while let Some(ch) = list_c.first_child() {
                list_c.remove(&ch);
            }
            let q = query.to_ascii_lowercase();
            for kb in parse_keybinds() {
                if !q.is_empty()
                    && !kb.combo.to_ascii_lowercase().contains(&q)
                    && !kb.description.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let row = GtkBox::new(Orientation::Horizontal, 12);
                row.add_css_class("aether-card");
                let combo = Label::new(Some(&kb.combo));
                combo.add_css_class("aether-badge");
                combo.add_css_class("aether-mono");
                let desc = Label::new(Some(&kb.description));
                desc.set_hexpand(true);
                desc.set_halign(Align::Start);
                row.append(&combo);
                row.append(&desc);
                list_c.append(&row);
            }
        })
    };

    {
        let pop = Rc::clone(&populate);
        search.connect_changed(move |e| pop(e.text().to_string()));
    }
    {
        let key_ctl = gtk4::EventControllerKey::new();
        let w = window.clone();
        key_ctl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk4::Key::Escape {
                w.set_visible(false);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(key_ctl);
    }

    let toggle: Rc<dyn Fn()> = {
        let win_ref = window.clone();
        let s_ref = search.clone();
        let pop = Rc::clone(&populate);
        Rc::new(move || {
            if win_ref.is_visible() {
                win_ref.set_visible(false);
            } else {
                s_ref.set_text("");
                pop(String::new());
                win_ref.present();
                s_ref.grab_focus();
            }
        })
    };
    KeybindsHandle { toggle }
}

pub struct FeedbackHandle {
    pub show_osd: Rc<dyn Fn(String, Option<f64>)>,
    pub push_toast: Rc<dyn Fn(DesktopNotification)>,
    pub show_color_pill: Rc<dyn Fn(PickedColor)>,
}

pub fn build_feedback_surfaces(app: &Application, state: SharedState) -> FeedbackHandle {
    // 1. Animated pill OSD at bottom-center
    let osd_win = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    osd_win.add_css_class("aether-transparent");
    osd_win.init_layer_shell();
    osd_win.set_namespace(Some("aether-osd"));
    osd_win.set_layer(Layer::Overlay);
    osd_win.set_anchor(Edge::Bottom, true);
    osd_win.set_margin(Edge::Bottom, 72);
    osd_win.set_keyboard_mode(KeyboardMode::None);

    let osd_pill = GtkBox::new(Orientation::Horizontal, 12);
    osd_pill.add_css_class("aether-osd");
    let osd_lbl = Label::new(None);
    osd_lbl.add_css_class("aether-tnum");
    let osd_bar = ProgressBar::new();
    osd_bar.set_size_request(130, 8);
    osd_bar.set_valign(Align::Center);
    osd_pill.append(&osd_lbl);
    osd_pill.append(&osd_bar);
    osd_win.set_child(Some(&osd_pill));

    let osd_seq = Rc::new(RefCell::new(0u64));
    let show_osd: Rc<dyn Fn(String, Option<f64>)> = {
        let w = osd_win.clone();
        let lbl = osd_lbl.clone();
        let bar = osd_bar.clone();
        let seq = Rc::clone(&osd_seq);
        let st_ref = Rc::clone(&state);
        Rc::new(move |text: String, fraction: Option<f64>| {
            if !st_ref.borrow().config.notifications.osd_enabled {
                return;
            }
            let dur = st_ref.borrow().config.notifications.osd_duration_ms;
            lbl.set_text(&text);
            if let Some(f) = fraction {
                bar.set_fraction(f.clamp(0.0, 1.0));
                bar.set_visible(true);
            } else {
                bar.set_visible(false);
            }
            w.present();
            let my_seq = {
                let mut s = seq.borrow_mut();
                *s += 1;
                *s
            };
            let w_hide = w.clone();
            let seq_chk = Rc::clone(&seq);
            glib::timeout_add_local_once(std::time::Duration::from_millis(dur.max(600)), move || {
                if *seq_chk.borrow() == my_seq {
                    w_hide.set_visible(false);
                }
            });
        })
    };

    // 2. Notification Toast Stack
    let toast_win = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    toast_win.add_css_class("aether-transparent");
    toast_win.init_layer_shell();
    toast_win.set_namespace(Some("aether-notifications"));
    toast_win.set_layer(Layer::Overlay);
    toast_win.set_anchor(Edge::Top, true);
    toast_win.set_anchor(Edge::Right, true);
    toast_win.set_margin(Edge::Top, 58);
    toast_win.set_margin(Edge::Right, 14);
    toast_win.set_keyboard_mode(KeyboardMode::None);

    let toast_stack = GtkBox::new(Orientation::Vertical, 8);
    toast_win.set_child(Some(&toast_stack));

    let push_toast: Rc<dyn Fn(DesktopNotification)> = {
        let tw = toast_win.clone();
        let stack = toast_stack.clone();
        let st_ref = Rc::clone(&state);
        Rc::new(move |notif: DesktopNotification| {
            let ncfg = st_ref.borrow().config.notifications.clone();
            if st_ref.borrow().config.control_center.dnd_enabled && notif.urgency < 2 {
                return;
            }
            if ncfg
                .muted_apps
                .iter()
                .any(|m| m.eq_ignore_ascii_case(&notif.app_name))
            {
                return;
            }
            tw.set_anchor(Edge::Top, ncfg.corner.starts_with("top"));
            tw.set_anchor(Edge::Bottom, ncfg.corner.starts_with("bottom"));
            tw.set_anchor(Edge::Right, ncfg.corner.ends_with("right"));
            tw.set_anchor(Edge::Left, ncfg.corner.ends_with("left"));

            let card = GtkBox::new(Orientation::Vertical, 4);
            card.add_css_class("aether-toast");
            if notif.urgency >= 2 {
                card.add_css_class("aether-toast-critical");
            }
            card.set_size_request(ncfg.toast_width, -1);

            let top = GtkBox::new(Orientation::Horizontal, 8);
            let app_lbl = Label::new(Some(&notif.app_name));
            app_lbl.add_css_class("aether-muted");
            app_lbl.set_hexpand(true);
            app_lbl.set_halign(Align::Start);
            let dismiss = Button::with_label("×");
            dismiss.add_css_class("aether-btn");
            let stack_d = stack.clone();
            let card_d = card.clone();
            let tw_d = tw.clone();
            dismiss.connect_clicked(move |_| {
                stack_d.remove(&card_d);
                if stack_d.first_child().is_none() {
                    tw_d.set_visible(false);
                }
            });
            top.append(&app_lbl);
            top.append(&dismiss);
            card.append(&top);

            let sum = Label::new(Some(&notif.summary));
            sum.set_halign(Align::Start);
            sum.add_css_class("aether-title");
            sum.set_wrap(true);
            card.append(&sum);

            if !notif.body.is_empty() {
                let body = Label::new(Some(&notif.body));
                body.set_halign(Align::Start);
                body.set_wrap(true);
                card.append(&body);
            }

            stack.prepend(&card);
            // Cap visible stack
            let mut count = 0;
            let mut child = stack.first_child();
            while let Some(c) = child {
                let next = c.next_sibling();
                count += 1;
                if count > ncfg.max_visible {
                    stack.remove(&c);
                }
                child = next;
            }
            tw.present();

            let timeout = match notif.urgency {
                0 => ncfg.timeout_low_ms,
                2 => ncfg.timeout_critical_ms,
                _ => ncfg.timeout_normal_ms,
            };
            if timeout > 0 {
                let stack_t = stack.clone();
                let card_t = card.clone();
                let tw_t = tw.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(timeout), move || {
                    if card_t.parent().is_some() {
                        stack_t.remove(&card_t);
                    }
                    if stack_t.first_child().is_none() {
                        tw_t.set_visible(false);
                    }
                });
            }
        })
    };

    // 3. Pro Eyedropper Swatch Pill (HEX / RGB / HSL / OKLCH + recent history)
    let color_win = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    color_win.add_css_class("aether-transparent");
    color_win.init_layer_shell();
    color_win.set_namespace(Some("aether-osd"));
    color_win.set_layer(Layer::Overlay);
    color_win.set_anchor(Edge::Bottom, true);
    color_win.set_margin(Edge::Bottom, 88);
    color_win.set_keyboard_mode(KeyboardMode::OnDemand);

    let show_color_pill: Rc<dyn Fn(PickedColor)> = {
        let cw = color_win.clone();
        Rc::new(move |picked: PickedColor| {
            let panel = GtkBox::new(Orientation::Vertical, 10);
            panel.add_css_class("aether-panel-surface");
            panel.set_size_request(420, -1);

            let top = GtkBox::new(Orientation::Horizontal, 10);
            let swatch = DrawingArea::new();
            swatch.set_content_width(40);
            swatch.set_content_height(40);
            let hex_draw = picked.hex.clone();
            swatch.set_draw_func(move |_, cr, w, h| {
                let rgb = aether_core::color::Rgb::from_hex(&hex_draw)
                    .unwrap_or(aether_core::color::Rgb::new(200, 80, 90));
                let (r, g, b) = rgb.as_f64();
                aether_ui::glass::rounded_rect_path(cr, 0.0, 0.0, f64::from(w), f64::from(h), 10.0);
                cr.set_source_rgb(r, g, b);
                let _ = cr.fill();
            });
            let head_lbl = Label::new(Some(&format!("Picked {}", picked.hex)));
            head_lbl.add_css_class("aether-title");
            head_lbl.set_hexpand(true);
            head_lbl.set_halign(Align::Start);
            let close_b = Button::with_label("×");
            close_b.add_css_class("aether-btn");
            let cw_c = cw.clone();
            close_b.connect_clicked(move |_| cw_c.set_visible(false));
            top.append(&swatch);
            top.append(&head_lbl);
            top.append(&close_b);
            panel.append(&top);

            let formats = GtkBox::new(Orientation::Vertical, 6);
            for (kind, val) in [
                ("HEX", picked.hex.clone()),
                ("RGB", picked.rgb.clone()),
                ("HSL", picked.hsl.clone()),
                ("OKLCH", picked.oklch.clone()),
            ] {
                let b = Button::with_label(&format!("{kind}:  {val}"));
                b.add_css_class("aether-btn");
                b.add_css_class("aether-mono");
                let v = val.clone();
                let cw_cp = cw.clone();
                b.connect_clicked(move |_| {
                    copy_text(&v);
                    cw_cp.set_visible(false);
                });
                formats.append(&b);
            }
            panel.append(&formats);

            let hist = load_color_history();
            if hist.len() > 1 {
                let hrow = GtkBox::new(Orientation::Horizontal, 6);
                for item in hist.iter().take(6) {
                    let b = Button::with_label(&item.hex);
                    b.add_css_class("aether-badge");
                    b.add_css_class("aether-mono");
                    let hex_v = item.hex.clone();
                    b.connect_clicked(move |_| copy_text(&hex_v));
                    hrow.append(&b);
                }
                panel.append(&hrow);
            }

            cw.set_child(Some(&panel));
            cw.present();
        })
    };

    FeedbackHandle {
        show_osd,
        push_toast,
        show_color_pill,
    }
}

pub struct WidgetsLayerHandle {
    pub rebuild: Rc<dyn Fn()>,
}

pub fn build_desktop_widgets(app: &Application, state: SharedState) -> WidgetsLayerHandle {
    let window = Window::builder()
        .application(app)
        .decorated(false)
        .resizable(false)
        .build();
    window.add_css_class("aether-transparent");
    window.init_layer_shell();
    window.set_namespace(Some("aether-widgets"));
    window.set_layer(Layer::Background);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
    window.set_margin(Edge::Top, 64);
    window.set_margin(Edge::Left, 32);
    window.set_keyboard_mode(KeyboardMode::None);

    let container = GtkBox::new(Orientation::Vertical, 14);
    window.set_child(Some(&container));

    let rebuild: Rc<dyn Fn()> = {
        let win_ref = window.clone();
        let cont = container.clone();
        let st_ref = Rc::clone(&state);
        Rc::new(move || {
            while let Some(ch) = cont.first_child() {
                cont.remove(&ch);
            }
            let st = st_ref.borrow();
            let wc = &st.config.widgets;
            let any = wc.show_clock || wc.show_weather || wc.show_vinyl || wc.show_telemetry || wc.show_notes;
            if !any || st.game_mode {
                win_ref.set_visible(false);
                return;
            }
            cont.set_opacity(wc.opacity.clamp(0.25, 1.0));

            if wc.show_clock {
                let card = GtkBox::new(Orientation::Vertical, 2);
                card.add_css_class("aether-panel-surface");
                let time = Label::new(Some(&Local::now().format("%H:%M").to_string()));
                time.add_css_class("aether-hero");
                time.add_css_class("aether-tnum");
                let date = Label::new(Some(&Local::now().format("%A, %B %d").to_string()));
                date.add_css_class("aether-secondary");
                card.append(&time);
                card.append(&date);
                cont.append(&card);
            }
            if wc.show_weather
                && let Some(ref wx) = st.weather
            {
                let card = GtkBox::new(Orientation::Vertical, 2);
                card.add_css_class("aether-panel-surface");
                let l = Label::new(Some(&format!("{}  {:.0}°  {}", wx.location, wx.temp, wx.condition)));
                l.add_css_class("aether-title");
                card.append(&l);
                cont.append(&card);
            }
            if wc.show_vinyl {
                let card = GtkBox::new(Orientation::Horizontal, 10);
                card.add_css_class("aether-panel-surface");
                let disc = DrawingArea::new();
                disc.set_content_width(42);
                disc.set_content_height(42);
                let pal = st.palette.clone();
                disc.set_draw_func(move |_, cr, w, h| {
                    let cx = f64::from(w) * 0.5;
                    let cy = f64::from(h) * 0.5;
                    let (pr, pg, pb) = pal.primary.as_f64();
                    cr.set_source_rgba(0.10, 0.10, 0.13, 0.95);
                    cr.arc(cx, cy, 19.0, 0.0, std::f64::consts::PI * 2.0);
                    let _ = cr.fill();
                    cr.set_source_rgba(pr, pg, pb, 0.92);
                    cr.arc(cx, cy, 7.0, 0.0, std::f64::consts::PI * 2.0);
                    let _ = cr.fill();
                    cr.set_source_rgba(0.10, 0.10, 0.13, 1.0);
                    cr.arc(cx, cy, 2.2, 0.0, std::f64::consts::PI * 2.0);
                    let _ = cr.fill();
                });
                let track = st
                    .media
                    .as_ref()
                    .map(|m| format!("{}\n{}", m.title, m.artist))
                    .unwrap_or_else(|| "Vinyl Deck Idle".to_string());
                let lbl = Label::new(Some(&track));
                card.append(&disc);
                card.append(&lbl);
                cont.append(&card);
            }
            if wc.show_telemetry {
                let card = GtkBox::new(Orientation::Horizontal, 12);
                card.add_css_class("aether-panel-surface");
                let lbl = Label::new(Some(&format!(
                    "CPU {:.0}%   RAM {:.0}%   TEMP {:.0}C",
                    st.telemetry.cpu_percent, st.telemetry.ram_percent, st.telemetry.temp_c
                )));
                lbl.add_css_class("aether-mono");
                card.append(&lbl);
                cont.append(&card);
            }
            if wc.show_notes {
                let card = GtkBox::new(Orientation::Vertical, 4);
                card.add_css_class("aether-panel-surface");
                let head = Label::new(Some("Sticky Note"));
                head.add_css_class("aether-muted");
                head.set_halign(Align::Start);
                let body = Label::new(Some(&wc.note_text));
                body.set_halign(Align::Start);
                body.set_wrap(true);
                card.append(&head);
                card.append(&body);
                cont.append(&card);
            }
            win_ref.present();
        })
    };

    rebuild();
    WidgetsLayerHandle { rebuild }
}

/// Native Wayland `ext-session-lock-v1` lockscreen via `gtk4-session-lock`.
/// Only invoked on explicit user command (`SUPER+L` or `aether ipc lock`).
pub fn activate_lockscreen(app: &Application, state: SharedState) {
    if !gtk4_session_lock::is_supported() {
        return;
    }
    let lock = SessionLockInstance::new();
    let app_clone = app.clone();
    let st_clone = Rc::clone(&state);

    lock.connect_monitor(move |inst, monitor| {
        let win = Window::builder()
            .application(&app_clone)
            .decorated(false)
            .build();
        win.add_css_class("aether-settings-window");

        let st = st_clone.borrow();
        let lcfg = st.config.lockscreen.clone();
        let wx_str = st
            .weather
            .as_ref()
            .map(|w| format!("{}  {:.0}°  {}", w.location, w.temp, w.condition))
            .unwrap_or_default();
        let media_str = st
            .media
            .as_ref()
            .filter(|m| !m.title.is_empty())
            .map(|m| format!("{} — {}", m.title, m.artist))
            .unwrap_or_default();
        drop(st);

        let center = GtkBox::new(Orientation::Vertical, 18);
        center.set_halign(Align::Center);
        center.set_valign(Align::Center);

        let fmt = if lcfg.format_24h { "%H:%M" } else { "%I:%M %p" };
        let clock = Label::new(Some(&Local::now().format(fmt).to_string()));
        clock.add_css_class("aether-hero");
        clock.add_css_class("aether-tnum");
        center.append(&clock);

        let date = Label::new(Some(&Local::now().format("%A, %d %B").to_string()));
        date.add_css_class("aether-title");
        center.append(&date);

        if lcfg.show_greeting {
            let greet = Label::new(Some(&lcfg.greeting_text));
            greet.add_css_class("aether-secondary");
            center.append(&greet);
        }
        if lcfg.show_weather && !wx_str.is_empty() {
            let w_lbl = Label::new(Some(&wx_str));
            w_lbl.add_css_class("aether-muted");
            center.append(&w_lbl);
        }
        if lcfg.show_media && !media_str.is_empty() {
            let m_lbl = Label::new(Some(&media_str));
            m_lbl.add_css_class("aether-badge");
            center.append(&m_lbl);
        }

        let card = GtkBox::new(Orientation::Vertical, 10);
        card.add_css_class("aether-panel-surface");
        card.set_size_request(320, -1);

        let pw = PasswordEntry::new();
        pw.set_property("placeholder-text", "Password to unlock");
        let status = Label::new(Some(if lcfg.fingerprint_ring {
            "Enter password or touch fingerprint sensor"
        } else {
            "Enter password"
        }));
        status.add_css_class("aether-muted");

        let inst_unlock = inst.clone();
        let status_pw = status.clone();
        pw.connect_activate(move |entry| {
            let pass = entry.text().to_string();
            entry.set_text("");
            if verify_user_password(&pass) {
                inst_unlock.unlock();
            } else {
                status_pw.set_text("Authentication failed — try again");
            }
        });

        card.append(&pw);
        card.append(&status);
        center.append(&card);
        win.set_child(Some(&center));
        inst.assign_window_to_monitor(&win, monitor);
        pw.grab_focus();
    });

    lock.lock();
}

fn verify_user_password(password: &str) -> bool {
    let user = std::env::var("USER").unwrap_or_default();
    if user.is_empty() || password.is_empty() {
        return false;
    }
    let Ok(mut child) = Command::new("/usr/bin/unix_chkpwd")
        .args([&user, "nullok"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = std::io::Write::write_all(&mut stdin, password.as_bytes());
        let _ = std::io::Write::write_all(&mut stdin, b"\0");
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}
