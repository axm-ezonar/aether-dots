use aether_core::color::{CURATED_PALETTES, Rgb};
use aether_core::hyprland::apply_game_mode;
use aether_core::system::{
    INSTALLABLE_CURSORS, apply_cursor_theme, apply_icon_theme, install_cursor_pack,
    scan_cursor_packs, scan_fonts, scan_icon_themes, set_power_profile,
};
use aether_core::wallpaper::{
    apply_wallpaper, download_wallhaven, list_local_wallpapers, search_wallhaven,
};
use aether_ui::glass::{GlassRenderParams, draw_liquid_glass_panel, rounded_rect_path};
use aether_ui::icons::{draw_battery_icon, draw_volume_icon, draw_wifi_icon};
use aether_ui::widgets::{
    make_cursor_preview_drawing, make_dropdown_row, make_palette_card, make_section_card,
    make_slider_row, make_toggle_row,
};
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, DrawingArea, Entry, FlowBox, Label, Orientation, Picture,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::state::{SharedState, notify_ui_refresh};

// Page 01: Overview & Quick Studio
pub fn page_overview(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);

    // Live mini desktop preview
    let preview_card = make_section_card(
        "Live Desktop Preview",
        Some("Reflects active theme style, Liquid Glass translucency, and resolved OKLCH palette."),
    );
    let preview = DrawingArea::new();
    preview.set_content_height(168);
    preview.set_hexpand(true);
    {
        let st_c = Rc::clone(&state);
        preview.set_draw_func(move |_, cr, w, h| {
            let st = st_c.borrow();
            let (wf, hf) = (f64::from(w), f64::from(h));
            let (pr, pg, pb) = st.palette.primary.as_f64();
            let (sr, sg, sb) = st.palette.secondary.as_f64();
            let (br, bg, bb) = st.palette.bg.as_f64();

            rounded_rect_path(cr, 0.0, 0.0, wf, hf, 14.0);
            cr.clip();

            let grad = cairo::LinearGradient::new(0.0, 0.0, wf, hf);
            grad.add_color_stop_rgb(0.0, br * 0.7 + pr * 0.3, bg * 0.7 + pg * 0.3, bb * 0.7 + pb * 0.3);
            grad.add_color_stop_rgb(1.0, br * 0.7 + sr * 0.3, bg * 0.7 + sg * 0.3, bb * 0.7 + sb * 0.3);
            let _ = cr.set_source(&grad);
            let _ = cr.paint();

            // Mini Top Bar
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: 12.0,
                    y: 10.0,
                    w: wf - 24.0,
                    h: 26.0,
                    radius: 10.0,
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: Some((wf * 0.5, 20.0)),
                    elevated: false,
                },
            );
            // Mini Dynamic Island
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: wf * 0.5 - 54.0,
                    y: 14.0,
                    w: 108.0,
                    h: 18.0,
                    radius: 9.0,
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: true,
                },
            );
            // Mini Tiled Windows
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: 18.0,
                    y: 48.0,
                    w: wf * 0.46,
                    h: 78.0,
                    radius: f64::from(st.config.theme.corner_radius).min(14.0),
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: false,
                },
            );
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: wf * 0.50,
                    y: 48.0,
                    w: wf * 0.46,
                    h: 78.0,
                    radius: f64::from(st.config.theme.corner_radius).min(14.0),
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: true,
                },
            );
            // Mini Dock
            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: wf * 0.5 - 88.0,
                    y: hf - 32.0,
                    w: 176.0,
                    h: 22.0,
                    radius: 9.0,
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: None,
                    elevated: false,
                },
            );
        });
    }
    preview_card.append(&preview);
    root.append(&preview_card);

    // Active Wallpaper + Palette card
    let wp_card = make_section_card("Active Adaptive Palette", None);
    let st = state.borrow();
    let wp_name = st
        .active_wallpaper
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "None detected".to_string());
    let info = Label::new(Some(&format!(
        "Source: {}   |   Palette: {} ({})   |   Wallpaper: {}   |   Primary: {}",
        st.config.palette.source,
        st.palette.name,
        st.palette.mode,
        wp_name,
        st.palette.primary.to_hex()
    )));
    info.set_halign(Align::Start);
    info.set_wrap(true);
    info.add_css_class("aether-mono");
    info.add_css_class("aether-secondary");
    wp_card.append(&info);

    let mode_cur = st.config.theme.mode.clone();
    let glass_cur = st.config.glass.translucency;
    let game_cur = st.game_mode;
    let focus_cur = st.focus_mode;
    drop(st);

    let quick_row = GtkBox::new(Orientation::Horizontal, 8);
    let mode_btn = Button::with_label(if mode_cur == "light" {
        "Switch to Dark Mode"
    } else {
        "Switch to Light Mode"
    });
    mode_btn.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        let pv = preview.clone();
        mode_btn.connect_clicked(move |b| {
            let next = {
                let mut st = st_c.borrow_mut();
                st.config.theme.mode = if st.config.theme.mode == "light" {
                    "dark".to_string()
                } else {
                    "light".to_string()
                };
                st.save_and_apply(false, true);
                st.config.theme.mode.clone()
            };
            b.set_label(if next == "light" {
                "Switch to Dark Mode"
            } else {
                "Switch to Light Mode"
            });
            pv.queue_draw();
            notify_ui_refresh(&st_c);
        });
    }

    let resync_btn = Button::with_label("Re-Extract From Live Wallpaper");
    resync_btn.add_css_class("aether-btn");
    {
        let st_c = Rc::clone(&state);
        let pv = preview.clone();
        resync_btn.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.config.palette.source = "wallpaper".to_string();
                st.active_wallpaper = aether_core::wallpaper::query_live_wallpaper(&st.config);
                st.save_and_apply(false, true);
            }
            pv.queue_draw();
            notify_ui_refresh(&st_c);
        });
    }

    quick_row.append(&mode_btn);
    quick_row.append(&resync_btn);
    wp_card.append(&quick_row);
    root.append(&wp_card);

    // Quick Controls card
    let ctrl_card = make_section_card("Quick Studio Controls", None);
    ctrl_card.append(&make_slider_row(
        "Glass Strength",
        0.45,
        0.95,
        0.02,
        glass_cur,
        "",
        {
            let st_c = Rc::clone(&state);
            let pv = preview.clone();
            move |v| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.glass.translucency = v;
                    st.save_and_apply(false, false);
                }
                pv.queue_draw();
                notify_ui_refresh(&st_c);
            }
        },
    ));
    ctrl_card.append(&make_toggle_row(
        "Game Mode",
        "Strip blur/shadows/animations/gaps and switch to Performance power profile.",
        game_cur,
        {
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
        },
    ));
    ctrl_card.append(&make_toggle_row(
        "Deep Focus Mode",
        "Hide dock and minimize distractions for deep coding sessions.",
        focus_cur,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                st_c.borrow_mut().focus_mode = on;
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&ctrl_card);

    root
}

// Page 02: Theme Styles & Presets
pub fn page_theme_styles(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let styles = [
        ("liquid-glass", "Liquid Glass", "Translucent tinted optics with refractive top rim and pointer sheen"),
        ("frosted-crystal", "Frosted Crystal", "Airy bright frost with lighter opacity and crisp hairlines"),
        ("minimal-pills", "Minimalist Floating Pills", "Split floating islands with zero heavy container chrome"),
        ("edge-to-edge", "Seamless Edge-to-Edge", "Docked full-width bar flush against monitor top edge"),
        ("editorial-matte", "Editorial Matte", "High-legibility matte cards with quiet neutral borders"),
        ("oled-contrast", "Pure OLED Contrast", "True black surface base with sharp accent contrast"),
        ("compact-pro", "Compact Pro", "Dense 32px precision bar and tighter radii for maximum screen area"),
        ("translucent-clean", "Translucent Neon-Free Glass", "Ultra-clear minimal tint letting the wallpaper breathe"),
    ];

    let cur_style = state.borrow().config.theme.style.clone();
    let grid = FlowBox::new();
    grid.set_max_children_per_line(2);
    grid.set_min_children_per_line(2);
    grid.set_column_spacing(12);
    grid.set_row_spacing(12);
    grid.set_selection_mode(gtk4::SelectionMode::None);

    for (id, name, desc) in styles {
        let btn = Button::new();
        btn.add_css_class(if cur_style == id {
            "aether-btn-accent"
        } else {
            "aether-card"
        });
        let vbox = GtkBox::new(Orientation::Vertical, 6);
        let t = Label::new(Some(name));
        t.set_halign(Align::Start);
        t.add_css_class("aether-title");
        let d = Label::new(Some(desc));
        d.set_halign(Align::Start);
        d.set_wrap(true);
        d.add_css_class("aether-muted");
        vbox.append(&t);
        vbox.append(&d);
        btn.set_child(Some(&vbox));

        let id_s = id.to_string();
        let st_c = Rc::clone(&state);
        btn.connect_clicked(move |_| {
            {
                let mut st = st_c.borrow_mut();
                st.config.theme.style = id_s.clone();
                match id_s.as_str() {
                    "edge-to-edge" => {
                        st.config.bar.style = "docked".to_string();
                        st.config.bar.height = 38;
                    }
                    "minimal-pills" => {
                        st.config.bar.style = "split-islands".to_string();
                        st.config.bar.height = 40;
                    }
                    "compact-pro" => {
                        st.config.bar.style = "floating".to_string();
                        st.config.bar.height = 32;
                        st.config.theme.corner_radius = 10;
                    }
                    _ => {
                        st.config.bar.style = "floating".to_string();
                        st.config.bar.height = 40;
                        st.config.theme.corner_radius = 16;
                    }
                }
                st.save_and_apply(true, false);
            }
            notify_ui_refresh(&st_c);
        });
        grid.insert(&btn, -1);
    }

    let card = make_section_card("Visual Identity Presets", Some("Switch Aether's entire surface architecture instantly."));
    card.append(&grid);
    root.append(&card);

    let radius_card = make_section_card("Global Geometry", None);
    let cur_r = f64::from(state.borrow().config.theme.corner_radius);
    radius_card.append(&make_slider_row(
        "Master Corner Radius (synced to Hyprland rounding)",
        6.0,
        24.0,
        1.0,
        cur_r,
        "px",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.theme.corner_radius = v.round() as i32;
                    st.save_and_apply(true, false);
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&radius_card);
    root
}

// Page 03: Liquid Glass & Optical Studio
pub fn page_liquid_glass(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let preview_card = make_section_card("Interactive Optical Preview", Some("Move pointer across preview to inspect live sheen and specular rim."));
    let preview = DrawingArea::new();
    preview.set_content_height(132);
    preview.set_hexpand(true);
    let ptr_pos: Rc<RefCell<Option<(f64, f64)>>> = Rc::new(RefCell::new(Some((240.0, 52.0))));

    {
        let st_c = Rc::clone(&state);
        let ptr_c = Rc::clone(&ptr_pos);
        preview.set_draw_func(move |_, cr, w, h| {
            let st = st_c.borrow();
            let (wf, hf) = (f64::from(w), f64::from(h));
            let (pr, pg, pb) = st.palette.primary.as_f64();
            let (sr, sg, sb) = st.palette.secondary.as_f64();
            rounded_rect_path(cr, 0.0, 0.0, wf, hf, 14.0);
            cr.clip();
            let bg = cairo::LinearGradient::new(0.0, 0.0, wf, hf);
            bg.add_color_stop_rgb(0.0, pr * 0.65, pg * 0.65, pb * 0.65);
            bg.add_color_stop_rgb(1.0, sr * 0.55, sg * 0.55, sb * 0.55);
            let _ = cr.set_source(&bg);
            let _ = cr.paint();

            draw_liquid_glass_panel(
                cr,
                &GlassRenderParams {
                    x: 24.0,
                    y: 22.0,
                    w: wf - 48.0,
                    h: hf - 44.0,
                    radius: f64::from(st.config.theme.corner_radius),
                    cfg: &st.config,
                    palette: &st.palette,
                    pointer: *ptr_c.borrow(),
                    elevated: true,
                },
            );
        });
    }
    {
        let motion = gtk4::EventControllerMotion::new();
        let ptr_m = Rc::clone(&ptr_pos);
        let pv = preview.clone();
        motion.connect_motion(move |_, x, y| {
            *ptr_m.borrow_mut() = Some((x, y));
            pv.queue_draw();
        });
        preview.add_controller(motion);
    }
    preview_card.append(&preview);
    root.append(&preview_card);

    let g = state.borrow().config.glass.clone();
    let card = make_section_card("Glass Optics & Compositor Blur (UHD 620 Tuned)", None);
    card.append(&make_slider_row("Glass Translucency", 0.45, 0.96, 0.02, g.translucency, "", {
        let st_c = Rc::clone(&state);
        let pv = preview.clone();
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.glass.translucency = v;
                st.save_and_apply(false, false);
            }
            pv.queue_draw();
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Backdrop Blur Size", 1.0, 12.0, 1.0, f64::from(g.blur_size), "px", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.glass.blur_size = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Backdrop Blur Passes", 1.0, 4.0, 1.0, f64::from(g.blur_passes), "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.glass.blur_passes = v.round() as i32;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Blur Noise", 0.0, 0.08, 0.005, g.blur_noise, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.glass.blur_noise = v;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Blur Vibrancy", 0.0, 0.8, 0.04, g.blur_vibrancy, "", {
        let st_c = Rc::clone(&state);
        move |v| {
            let mut st = st_c.borrow_mut();
            st.config.glass.blur_vibrancy = v;
            st.save_and_apply(true, false);
        }
    }));
    card.append(&make_slider_row("Specular Rim Intensity", 0.05, 0.60, 0.02, g.specular_rim, "", {
        let st_c = Rc::clone(&state);
        let pv = preview.clone();
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.glass.specular_rim = v;
                st.save_and_apply(false, false);
            }
            pv.queue_draw();
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_slider_row("Refraction Edge Thickness", 0.0, 3.0, 0.1, g.refraction_thickness, "px", {
        let st_c = Rc::clone(&state);
        let pv = preview.clone();
        move |v| {
            {
                let mut st = st_c.borrow_mut();
                st.config.glass.refraction_thickness = v;
                st.save_and_apply(false, false);
            }
            pv.queue_draw();
            notify_ui_refresh(&st_c);
        }
    }));
    card.append(&make_toggle_row(
        "Pointer-Reactive Specular Sheen",
        "Subtle light reflection tracking cursor movement on glass surfaces.",
        g.pointer_sheen,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.glass.pointer_sheen = on;
                st.save_and_apply(false, false);
            }
        },
    ));
    card.append(&make_toggle_row(
        "Adaptive Wallpaper Luminance Tint",
        "Modulate glass density dynamically based on sampled wallpaper brightness.",
        g.adaptive_luminance_tint,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.glass.adaptive_luminance_tint = on;
                st.save_and_apply(false, false);
            }
        },
    ));
    root.append(&card);
    root
}

// Page 04: Color Palette Studio (Live Wallpaper -> Extracted Swatches + 26 Curated Palettes)
pub fn page_color_palettes(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);

    // Live Verification Strip: Active Wallpaper -> Extracted Swatches
    let verify_card = make_section_card(
        "Active Wallpaper -> Extracted OKLCH Swatches",
        Some("Live verification proving adaptive color sync directly from your running wallpaper."),
    );
    let verify_row = GtkBox::new(Orientation::Horizontal, 14);
    let st = state.borrow();
    if let Some(ref wp) = st.active_wallpaper
        && wp.is_file()
    {
        let pic = Picture::for_filename(wp);
        pic.set_size_request(144, 82);
        verify_row.append(&pic);
    }

    let swatch_col = GtkBox::new(Orientation::Vertical, 6);
    swatch_col.set_hexpand(true);
    let wp_lbl = Label::new(Some(&format!(
        "Detected: {}   (Luminance {:.2})",
        st.palette.wallpaper_path, st.palette.wallpaper_luminance
    )));
    wp_lbl.set_halign(Align::Start);
    wp_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
    wp_lbl.add_css_class("aether-mono");
    wp_lbl.add_css_class("aether-muted");
    swatch_col.append(&wp_lbl);

    let swatch_strip = DrawingArea::new();
    swatch_strip.set_content_height(56);
    swatch_strip.set_hexpand(true);
    {
        let st_s = Rc::clone(&state);
        swatch_strip.set_draw_func(move |_, cr, w, h| {
            let p = &st_s.borrow().palette;
            let tokens = [
                ("Pri", p.primary),
                ("Sec", p.secondary),
                ("Ter", p.tertiary),
                ("Base", p.surface_base),
                ("Card", p.surface_raised),
                ("Text", p.text_primary),
            ];
            let gap = 6.0;
            let sw = ((f64::from(w) - gap * (tokens.len() as f64 - 1.0)) / tokens.len() as f64).max(32.0);
            let bar_h = (f64::from(h) - 26.0).max(16.0);
            for (i, (name, rgb)) in tokens.iter().enumerate() {
                let x = i as f64 * (sw + gap);
                let (r, g, b) = rgb.as_f64();
                rounded_rect_path(cr, x, 0.0, sw, bar_h, 6.0);
                cr.set_source_rgb(r, g, b);
                let _ = cr.fill();

                let (tr, tg, tb) = p.text_primary.as_f64();
                cr.select_font_face("Inter", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
                cr.set_font_size(9.5);
                cr.set_source_rgba(tr, tg, tb, 0.86);
                cr.move_to(x + 1.0, bar_h + 12.0);
                let _ = cr.show_text(name);

                cr.select_font_face("JetBrainsMono Nerd Font", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
                cr.set_font_size(8.5);
                cr.set_source_rgba(tr, tg, tb, 0.62);
                cr.move_to(x + 1.0, bar_h + 23.0);
                let _ = cr.show_text(&rgb.to_hex());
            }
        });
    }
    swatch_col.append(&swatch_strip);
    verify_row.append(&swatch_col);
    verify_card.append(&verify_row);

    let cur_source = st.config.palette.source.clone();
    let cur_scheme = st.config.palette.matugen_scheme.clone();
    let cur_preset = st.config.palette.preset.clone();
    let cur_sync = st.config.palette.sync_system_apps;
    let c_pri = st.config.palette.custom_primary.clone();
    let c_sec = st.config.palette.custom_secondary.clone();
    let c_surf = st.config.palette.custom_surface.clone();
    drop(st);

    verify_card.append(&make_dropdown_row(
        "Color Source",
        &["wallpaper", "preset", "custom"],
        &cur_source,
        {
            let st_c = Rc::clone(&state);
            let sw = swatch_strip.clone();
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.palette.source = val;
                    st.save_and_apply(false, true);
                }
                sw.queue_draw();
                notify_ui_refresh(&st_c);
            }
        },
    ));
    verify_card.append(&make_dropdown_row(
        "Matugen / OKLCH Algorithm",
        &["vibrant", "tonal-spot", "expressive", "fidelity", "content", "neutral", "monochrome"],
        &cur_scheme,
        {
            let st_c = Rc::clone(&state);
            let sw = swatch_strip.clone();
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.palette.matugen_scheme = val;
                    st.save_and_apply(false, true);
                }
                sw.queue_draw();
                notify_ui_refresh(&st_c);
            }
        },
    ));
    verify_card.append(&make_toggle_row(
        "Atomic OS Sync (Hyprland, Kitty, Ghostty, Fish, Btop, GTK3/4, Qt5/6)",
        "Write and apply system themes on every palette or wallpaper change.",
        cur_sync,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.palette.sync_system_apps = on;
                st.save_and_apply(false, on);
            }
        },
    ));
    root.append(&verify_card);

    // 26 Built-in Curated Palettes
    let curated_card = make_section_card(
        "Curated Color Palettes (26 Built-In)",
        Some("Select any palette card to apply instantly across Aether and system applications."),
    );
    let flow = FlowBox::new();
    flow.set_max_children_per_line(3);
    flow.set_min_children_per_line(2);
    flow.set_column_spacing(8);
    flow.set_row_spacing(8);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    for pal in CURATED_PALETTES {
        let selected = cur_source == "preset" && cur_preset == pal.id;
        let card_btn = make_palette_card(pal, selected, {
            let st_c = Rc::clone(&state);
            let sw = swatch_strip.clone();
            move |preset_id| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.palette.source = "preset".to_string();
                    st.config.palette.preset = preset_id;
                    st.save_and_apply(false, true);
                }
                sw.queue_draw();
                notify_ui_refresh(&st_c);
            }
        });
        flow.insert(&card_btn, -1);
    }
    curated_card.append(&flow);
    root.append(&curated_card);

    // Custom Hex Token Pickers
    let custom_card = make_section_card("Custom Palette Tokens", None);
    let crow = GtkBox::new(Orientation::Horizontal, 8);
    let e_pri = Entry::builder().text(&c_pri).placeholder_text("#primary").build();
    let e_sec = Entry::builder().text(&c_sec).placeholder_text("#secondary").build();
    let e_surf = Entry::builder().text(&c_surf).placeholder_text("#surface").build();
    let apply_custom = Button::with_label("Apply Custom");
    apply_custom.add_css_class("aether-btn-accent");
    {
        let st_c = Rc::clone(&state);
        let sw = swatch_strip.clone();
        let ep = e_pri.clone();
        let es = e_sec.clone();
        let esu = e_surf.clone();
        apply_custom.connect_clicked(move |_| {
            if Rgb::from_hex(&ep.text()).is_some() {
                let mut st = st_c.borrow_mut();
                st.config.palette.source = "custom".to_string();
                st.config.palette.custom_primary = ep.text().to_string();
                st.config.palette.custom_secondary = es.text().to_string();
                st.config.palette.custom_surface = esu.text().to_string();
                st.save_and_apply(false, true);
                drop(st);
                sw.queue_draw();
                notify_ui_refresh(&st_c);
            }
        });
    }
    crow.append(&e_pri);
    crow.append(&e_sec);
    crow.append(&e_surf);
    crow.append(&apply_custom);
    custom_card.append(&crow);
    root.append(&custom_card);

    root
}

// Page 05: Adaptive Wallpaper Studio (Local Gallery + Wallhaven + Transitions + Video)
pub fn page_wallpapers(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let wcfg = state.borrow().config.wallpaper.clone();

    let ctrl_card = make_section_card("Wallpaper Engine & Transitions", None);
    ctrl_card.append(&make_dropdown_row(
        "Shader Wipe Transition (awww)",
        &["grow", "wipe", "wave", "fade", "outer", "any"],
        &wcfg.transition,
        {
            let st_c = Rc::clone(&state);
            move |val| {
                let mut st = st_c.borrow_mut();
                st.config.wallpaper.transition = val;
                let _ = st.config.save();
            }
        },
    ));
    ctrl_card.append(&make_toggle_row(
        "Auto-Extract Adaptive Palette on Wallpaper Change",
        "Recompute OKLCH palette and refresh Hyprland, terminals, GTK, and Qt immediately.",
        wcfg.auto_extract_palette,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.wallpaper.auto_extract_palette = on;
                let _ = st.config.save();
            }
        },
    ));
    ctrl_card.append(&make_toggle_row(
        "Pause Video Wallpapers on Battery",
        "Auto-suspend mpvpaper when discharging to preserve ThinkPad battery life.",
        wcfg.video_pause_on_battery,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.wallpaper.video_pause_on_battery = on;
                let _ = st.config.save();
            }
        },
    ));
    ctrl_card.append(&make_toggle_row(
        "Pause Video Wallpapers on Fullscreen",
        "Halt background video decoding whenever a fullscreen window is active.",
        wcfg.video_pause_on_fullscreen,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.wallpaper.video_pause_on_fullscreen = on;
                let _ = st.config.save();
            }
        },
    ));
    root.append(&ctrl_card);

    // Local Gallery with search + favorites filter
    let local_card = make_section_card("Local Wallpaper Gallery", Some(&wcfg.directory));
    let filter_row = GtkBox::new(Orientation::Horizontal, 8);
    let search_local = Entry::new();
    search_local.set_placeholder_text(Some("Filter local wallpapers..."));
    search_local.set_hexpand(true);
    let fav_only = gtk4::ToggleButton::with_label("Favorites Only");
    fav_only.add_css_class("aether-btn");
    filter_row.append(&search_local);
    filter_row.append(&fav_only);
    local_card.append(&filter_row);

    let flow = FlowBox::new();
    flow.set_max_children_per_line(4);
    flow.set_min_children_per_line(2);
    flow.set_column_spacing(10);
    flow.set_row_spacing(10);
    flow.set_selection_mode(gtk4::SelectionMode::None);
    local_card.append(&flow);

    let populate_local: Rc<dyn Fn(String, bool)> = {
        let fl = flow.clone();
        let st_c = Rc::clone(&state);
        Rc::new(move |query: String, only_favs: bool| {
            while let Some(ch) = fl.first_child() {
                fl.remove(&ch);
            }
            let (dir, favs) = {
                let st = st_c.borrow();
                (
                    PathBuf::from(&st.config.wallpaper.directory),
                    st.config.wallpaper.favorites.clone(),
                )
            };
            let q = query.to_ascii_lowercase();
            let items = list_local_wallpapers(&dir);
            for wp in items
                .into_iter()
                .filter(|w| {
                    (q.is_empty() || w.name.to_ascii_lowercase().contains(&q))
                        && (!only_favs || favs.contains(&w.path.to_string_lossy().to_string()))
                })
                .take(24)
            {
                let tile = GtkBox::new(Orientation::Vertical, 4);
                tile.add_css_class("aether-card");
                if !wp.is_video {
                    let pic = Picture::for_filename(&wp.path);
                    pic.set_size_request(164, 96);
                    tile.append(&pic);
                } else {
                    let vid = Label::new(Some("VIDEO WALLPAPER"));
                    vid.add_css_class("aether-badge");
                    tile.append(&vid);
                }
                let name = Label::new(Some(&wp.name));
                name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                name.set_max_width_chars(18);
                name.add_css_class("aether-muted");
                tile.append(&name);

                let actions = GtkBox::new(Orientation::Horizontal, 4);
                let apply_b = Button::with_label("Apply");
                apply_b.add_css_class("aether-btn-accent");
                apply_b.set_hexpand(true);
                let wp_path = wp.path.clone();
                let st_apply = Rc::clone(&st_c);
                apply_b.connect_clicked(move |_| {
                    let cfg = st_apply.borrow().config.clone();
                    if apply_wallpaper(&cfg, &wp_path).is_ok() {
                        let mut st = st_apply.borrow_mut();
                        st.config.wallpaper.current = wp_path.to_string_lossy().into_owned();
                        st.active_wallpaper = Some(wp_path.clone());
                        if st.config.wallpaper.auto_extract_palette {
                            st.config.palette.source = "wallpaper".to_string();
                        }
                        st.save_and_apply(false, true);
                        drop(st);
                        notify_ui_refresh(&st_apply);
                    }
                });

                let is_fav = favs.contains(&wp.path.to_string_lossy().to_string());
                let fav_b = Button::with_label(if is_fav { "Saved" } else { "Fav" });
                fav_b.add_css_class("aether-btn");
                let wp_str = wp.path.to_string_lossy().into_owned();
                let st_fav = Rc::clone(&st_c);
                fav_b.connect_clicked(move |b| {
                    let mut st = st_fav.borrow_mut();
                    if let Some(pos) = st.config.wallpaper.favorites.iter().position(|x| x == &wp_str)
                    {
                        st.config.wallpaper.favorites.remove(pos);
                        b.set_label("Fav");
                    } else {
                        st.config.wallpaper.favorites.push(wp_str.clone());
                        b.set_label("Saved");
                    }
                    let _ = st.config.save();
                });

                actions.append(&apply_b);
                actions.append(&fav_b);
                tile.append(&actions);
                fl.insert(&tile, -1);
            }
        })
    };

    populate_local(String::new(), false);
    {
        let pop = Rc::clone(&populate_local);
        let fo = fav_only.clone();
        search_local.connect_changed(move |e| pop(e.text().to_string(), fo.is_active()));
    }
    {
        let pop = Rc::clone(&populate_local);
        let se = search_local.clone();
        fav_only.connect_toggled(move |t| pop(se.text().to_string(), t.is_active()));
    }
    root.append(&local_card);

    // Wallhaven Online Browser & 1-Click Download
    let wh_card = make_section_card("Wallhaven Online Browser", Some("Search high-res 1080p+ wallpapers and download directly into ~/Pictures/Wallpapers."));
    let wh_row = GtkBox::new(Orientation::Horizontal, 8);
    let wh_entry = Entry::new();
    wh_entry.set_placeholder_text(Some("Search Wallhaven (e.g. minimalist red abstract)..."));
    wh_entry.set_hexpand(true);
    let wh_btn = Button::with_label("Search Wallhaven");
    wh_btn.add_css_class("aether-btn-accent");
    let wh_results = GtkBox::new(Orientation::Vertical, 6);
    {
        let e = wh_entry.clone();
        let res_box = wh_results.clone();
        let st_c = Rc::clone(&state);
        wh_btn.connect_clicked(move |_| {
            while let Some(ch) = res_box.first_child() {
                res_box.remove(&ch);
            }
            match search_wallhaven(&e.text(), 1) {
                Ok(items) => {
                    for item in items.into_iter().take(6) {
                        let r = GtkBox::new(Orientation::Horizontal, 8);
                        let lbl = Label::new(Some(&format!(
                            "Wallhaven {}  ({})",
                            item.id, item.resolution
                        )));
                        lbl.set_hexpand(true);
                        lbl.set_halign(Align::Start);
                        let dl = Button::with_label("Download & Apply");
                        dl.add_css_class("aether-btn");
                        let it = item.clone();
                        let st_dl = Rc::clone(&st_c);
                        dl.connect_clicked(move |b| {
                            let target = PathBuf::from(&st_dl.borrow().config.wallpaper.directory);
                            match download_wallhaven(&it, &target) {
                                Ok(saved_path) => {
                                    let cfg = st_dl.borrow().config.clone();
                                    let _ = apply_wallpaper(&cfg, &saved_path);
                                    let mut st = st_dl.borrow_mut();
                                    st.config.wallpaper.current =
                                        saved_path.to_string_lossy().into_owned();
                                    st.active_wallpaper = Some(saved_path);
                                    st.config.palette.source = "wallpaper".to_string();
                                    st.save_and_apply(false, true);
                                    drop(st);
                                    notify_ui_refresh(&st_dl);
                                    b.set_label("Applied");
                                }
                                Err(err) => b.set_label(&err),
                            }
                        });
                        r.append(&lbl);
                        r.append(&dl);
                        res_box.append(&r);
                    }
                }
                Err(err) => {
                    let lbl = Label::new(Some(&err));
                    lbl.add_css_class("aether-muted");
                    res_box.append(&lbl);
                }
            }
        });
    }
    wh_row.append(&wh_entry);
    wh_row.append(&wh_btn);
    wh_card.append(&wh_row);
    wh_card.append(&wh_results);
    root.append(&wh_card);

    root
}

// Page 06: Cursor Studio (Auto-Scan + Multi-State Visual Preview + 1-Click Installer)
pub fn page_cursor(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let ccfg = state.borrow().config.cursor.clone();
    let pal_rc = Rc::new(RefCell::new(state.borrow().palette.clone()));

    let settings_card = make_section_card("Cursor Size & Live Sync", None);
    let preview = make_cursor_preview_drawing(Rc::clone(&pal_rc), ccfg.size);
    settings_card.append(&preview);

    settings_card.append(&make_slider_row(
        "Cursor Size",
        16.0,
        64.0,
        2.0,
        f64::from(ccfg.size),
        "px",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                let sz = v.round() as i32;
                let (theme, sync) = {
                    let mut st = st_c.borrow_mut();
                    st.config.cursor.size = sz;
                    let _ = st.config.save();
                    (st.config.cursor.theme.clone(), st.config.cursor.sync_gtk_qt)
                };
                apply_cursor_theme(&theme, sz, sync);
            }
        },
    ));
    settings_card.append(&make_slider_row(
        "Inactivity Auto-Hide Timeout",
        0.0,
        30.0,
        1.0,
        ccfg.inactive_timeout,
        "s",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                let mut st = st_c.borrow_mut();
                st.config.cursor.inactive_timeout = v;
                st.save_and_apply(true, false);
            }
        },
    ));
    settings_card.append(&make_toggle_row(
        "Sync Across Hyprland, GTK3/4, Qt5/6 & ~/.icons/default",
        "Apply cursor theme atomically across Wayland and XWayland applications.",
        ccfg.sync_gtk_qt,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                let mut st = st_c.borrow_mut();
                st.config.cursor.sync_gtk_qt = on;
                let _ = st.config.save();
            }
        },
    ));
    root.append(&settings_card);

    // Installed Packs
    let packs_card = make_section_card("Installed Hyprcursor & XCursor Packs", None);
    let flow = FlowBox::new();
    flow.set_max_children_per_line(2);
    flow.set_column_spacing(8);
    flow.set_row_spacing(8);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    for pack in scan_cursor_packs() {
        let btn = Button::new();
        btn.add_css_class(if pack.name == ccfg.theme {
            "aether-nav-btn-active"
        } else {
            "aether-card"
        });
        let vbox = GtkBox::new(Orientation::Vertical, 4);
        let badge = match (pack.is_hyprcursor, pack.is_xcursor) {
            (true, true) => "Hyprcursor + XCursor",
            (true, false) => "Hyprcursor",
            _ => "XCursor",
        };
        let title = Label::new(Some(&pack.name));
        title.set_halign(Align::Start);
        let sub = Label::new(Some(badge));
        sub.set_halign(Align::Start);
        sub.add_css_class("aether-muted");
        vbox.append(&title);
        vbox.append(&sub);
        btn.set_child(Some(&vbox));

        let name = pack.name.clone();
        let st_c = Rc::clone(&state);
        btn.connect_clicked(move |_| {
            let (sz, sync) = {
                let mut st = st_c.borrow_mut();
                st.config.cursor.theme = name.clone();
                let _ = st.config.save();
                (st.config.cursor.size, st.config.cursor.sync_gtk_qt)
            };
            apply_cursor_theme(&name, sz, sync);
        });
        flow.insert(&btn, -1);
    }
    packs_card.append(&flow);
    root.append(&packs_card);

    // 1-Click Cursor Pack Installer
    let inst_card = make_section_card(
        "1-Click Cursor Pack Installer",
        Some("Downloads directly from upstream GitHub releases into ~/.local/share/icons/."),
    );
    let inst_flow = FlowBox::new();
    inst_flow.set_max_children_per_line(2);
    inst_flow.set_column_spacing(8);
    inst_flow.set_row_spacing(8);
    inst_flow.set_selection_mode(gtk4::SelectionMode::None);

    for pack in INSTALLABLE_CURSORS {
        let btn = Button::with_label(&format!("Install {}", pack.label));
        btn.add_css_class("aether-btn");
        let id = pack.id.to_string();
        let st_c = Rc::clone(&state);
        btn.connect_clicked(move |b| {
            b.set_label("Installing...");
            match install_cursor_pack(&id) {
                Ok(msg) => {
                    let (sz, sync) = {
                        let mut st = st_c.borrow_mut();
                        st.config.cursor.theme = id.clone();
                        let _ = st.config.save();
                        (st.config.cursor.size, st.config.cursor.sync_gtk_qt)
                    };
                    apply_cursor_theme(&id, sz, sync);
                    b.set_label(&msg);
                }
                Err(err) => b.set_label(&err),
            }
        });
        inst_flow.insert(&btn, -1);
    }
    inst_card.append(&inst_flow);
    root.append(&inst_card);

    root
}

// Page 07: Modern Icon Studio
pub fn page_icons(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let icfg = state.borrow().config.icons.clone();

    let preview_card = make_section_card("Modern Custom Vector Icons Preview", None);
    let preview = DrawingArea::new();
    preview.set_content_height(56);
    preview.set_hexpand(true);
    {
        let st_c = Rc::clone(&state);
        preview.set_draw_func(move |_, cr, _w, _h| {
            let st = st_c.borrow();
            let stroke = st.config.icons.stroke_weight;
            let _ = cr.save();
            cr.translate(16.0, 14.0);
            draw_battery_icon(cr, (32.0, 22.0), st.battery.percent.max(68.0), false, &st.config.icons.battery_style, stroke, &st.palette);
            cr.translate(54.0, 0.0);
            draw_battery_icon(cr, (32.0, 22.0), 84.0, true, &st.config.icons.battery_style, stroke, &st.palette);
            cr.translate(54.0, 0.0);
            draw_battery_icon(cr, (32.0, 22.0), 12.0, false, &st.config.icons.battery_style, stroke, &st.palette);
            cr.translate(54.0, 0.0);
            draw_wifi_icon(cr, 22.0, 22.0, true, 85, stroke, &st.palette);
            cr.translate(42.0, 0.0);
            draw_volume_icon(cr, 22.0, 22.0, 72.0, false, stroke, &st.palette);
            let _ = cr.restore();
        });
    }
    preview_card.append(&preview);

    preview_card.append(&make_dropdown_row(
        "Battery Capsule Style",
        &["filled", "percentage-inside", "minimal", "ring"],
        &icfg.battery_style,
        {
            let st_c = Rc::clone(&state);
            let pv = preview.clone();
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.icons.battery_style = val;
                    let _ = st.config.save();
                }
                pv.queue_draw();
                notify_ui_refresh(&st_c);
            }
        },
    ));
    preview_card.append(&make_slider_row(
        "Vector Icon Stroke Weight",
        1.2,
        2.2,
        0.1,
        icfg.stroke_weight,
        "px",
        {
            let st_c = Rc::clone(&state);
            let pv = preview.clone();
            move |v| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.icons.stroke_weight = v;
                    let _ = st.config.save();
                }
                pv.queue_draw();
                notify_ui_refresh(&st_c);
            }
        },
    ));
    preview_card.append(&make_toggle_row(
        "Show Battery Percentage Label Beside Capsule",
        "Displays tabular numeric battery percentage next to the vector capsule.",
        icfg.show_battery_percent,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.icons.show_battery_percent = on;
                    let _ = st.config.save();
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&preview_card);

    let sys_card = make_section_card("System Icon Theme (Dock, Launcher, GTK & Qt)", None);
    let themes = scan_icon_themes();
    let theme_refs: Vec<&str> = themes.iter().map(String::as_str).collect();
    if !theme_refs.is_empty() {
        sys_card.append(&make_dropdown_row(
            "Active System Icon Pack",
            &theme_refs,
            &icfg.system_theme,
            {
                let st_c = Rc::clone(&state);
                move |val| {
                    apply_icon_theme(&val);
                    let mut st = st_c.borrow_mut();
                    st.config.icons.system_theme = val;
                    let _ = st.config.save();
                    drop(st);
                    notify_ui_refresh(&st_c);
                }
            },
        ));
    }
    root.append(&sys_card);
    root
}

// Page 08: Typography & Scale
pub fn page_typography(state: SharedState) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 14);
    let tcfg = state.borrow().config.typography.clone();
    let fonts = scan_fonts();
    let font_refs: Vec<&str> = fonts.iter().take(80).map(String::as_str).collect();

    let spec_card = make_section_card("Live Typography Specimen", None);
    let hero = Label::new(Some("Aether Liquid Glass  ·  12:48:09"));
    hero.add_css_class("aether-hero");
    hero.add_css_class("aether-tnum");
    hero.set_halign(Align::Start);
    let mono = Label::new(Some("CPU 14.2%   RAM 6.8/32.0 GB   TEMP 44C   ZOOM 1.00x"));
    mono.add_css_class("aether-mono");
    mono.set_halign(Align::Start);
    spec_card.append(&hero);
    spec_card.append(&mono);
    root.append(&spec_card);

    let card = make_section_card("Font Families & Global UI Scale", None);
    if !font_refs.is_empty() {
        card.append(&make_dropdown_row("UI Sans Font", &font_refs, &tcfg.ui_font, {
            let st_c = Rc::clone(&state);
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.typography.ui_font = val;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        }));
        card.append(&make_dropdown_row("Monospace / Telemetry Font", &font_refs, &tcfg.mono_font, {
            let st_c = Rc::clone(&state);
            move |val| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.typography.mono_font = val;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        }));
        card.append(&make_dropdown_row("Lockscreen Display Font", &font_refs, &tcfg.display_font, {
            let st_c = Rc::clone(&state);
            move |val| {
                let mut st = st_c.borrow_mut();
                st.config.typography.display_font = val;
                let _ = st.config.save();
            }
        }));
    }

    card.append(&make_slider_row(
        "Global UI Scale",
        0.85,
        1.25,
        0.05,
        tcfg.ui_scale,
        "x",
        {
            let st_c = Rc::clone(&state);
            move |v| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.typography.ui_scale = v;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    card.append(&make_toggle_row(
        "Tabular Numerals (tnum)",
        "Prevents horizontal jitter on clocks, percentages, temps, and timers.",
        tcfg.tabular_numerals,
        {
            let st_c = Rc::clone(&state);
            move |on| {
                {
                    let mut st = st_c.borrow_mut();
                    st.config.typography.tabular_numerals = on;
                    st.save_and_apply(false, false);
                }
                notify_ui_refresh(&st_c);
            }
        },
    ));
    root.append(&card);

    let _ = Path::new("");
    root
}
