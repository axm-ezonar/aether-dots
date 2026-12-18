use aether_core::color::{CuratedPalette, ResolvedPalette, Rgb};
use cairo::Context;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, DrawingArea, DropDown, Label, Orientation, Scale, StringList, Switch};
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use crate::glass::rounded_rect_path;

pub fn make_section_card(title: &str, subtitle: Option<&str>) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 10);
    card.add_css_class("aether-card");

    let head = GtkBox::new(Orientation::Vertical, 2);
    let lbl = Label::new(Some(title));
    lbl.set_halign(Align::Start);
    lbl.add_css_class("aether-title");
    head.append(&lbl);

    if let Some(sub) = subtitle {
        let sub_lbl = Label::new(Some(sub));
        sub_lbl.set_halign(Align::Start);
        sub_lbl.set_wrap(true);
        sub_lbl.add_css_class("aether-muted");
        head.append(&sub_lbl);
    }
    card.append(&head);
    card
}

pub fn make_toggle_row(
    label: &str,
    description: &str,
    active: bool,
    on_toggle: impl Fn(bool) + 'static,
) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    row.set_hexpand(true);

    let text_col = GtkBox::new(Orientation::Vertical, 2);
    text_col.set_hexpand(true);
    let title = Label::new(Some(label));
    title.set_halign(Align::Start);
    text_col.append(&title);
    if !description.is_empty() {
        let desc = Label::new(Some(description));
        desc.set_halign(Align::Start);
        desc.set_wrap(true);
        desc.add_css_class("aether-muted");
        text_col.append(&desc);
    }

    let sw = Switch::new();
    sw.set_active(active);
    sw.set_valign(Align::Center);
    sw.connect_state_set(move |_, state| {
        on_toggle(state);
        glib::Propagation::Proceed
    });

    row.append(&text_col);
    row.append(&sw);
    row
}

pub fn make_slider_row(
    label: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    unit: &str,
    on_change: impl Fn(f64) + 'static,
) -> GtkBox {
    let outer = GtkBox::new(Orientation::Vertical, 4);
    outer.set_hexpand(true);

    let top = GtkBox::new(Orientation::Horizontal, 8);
    let title = Label::new(Some(label));
    title.set_halign(Align::Start);
    title.set_hexpand(true);
    let val_lbl = Label::new(Some(&format_slider_value(value, step, unit)));
    val_lbl.add_css_class("aether-mono");
    val_lbl.add_css_class("aether-secondary");
    top.append(&title);
    top.append(&val_lbl);

    let scale = Scale::with_range(Orientation::Horizontal, min, max, step);
    scale.set_value(value);
    scale.set_draw_value(false);
    scale.set_hexpand(true);

    let unit_owned = unit.to_string();
    scale.connect_value_changed(move |s| {
        let v = s.value();
        val_lbl.set_text(&format_slider_value(v, step, &unit_owned));
        on_change(v);
    });

    outer.append(&top);
    outer.append(&scale);
    outer
}

fn format_slider_value(value: f64, step: f64, unit: &str) -> String {
    if step >= 1.0 {
        format!("{:.0}{unit}", value.round())
    } else if step >= 0.05 {
        format!("{value:.2}{unit}")
    } else {
        format!("{value:.3}{unit}")
    }
}

pub fn make_dropdown_row(
    label: &str,
    options: &[&str],
    selected: &str,
    on_select: impl Fn(String) + 'static,
) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    row.set_hexpand(true);

    let lbl = Label::new(Some(label));
    lbl.set_halign(Align::Start);
    lbl.set_hexpand(true);

    let list = StringList::new(options);
    let dd = DropDown::new(Some(list), gtk4::Expression::NONE);
    let init_idx = options
        .iter()
        .position(|&o| o == selected)
        .unwrap_or(0) as u32;
    dd.set_selected(init_idx);

    let owned_opts: Vec<String> = options.iter().map(|s| (*s).to_string()).collect();
    dd.connect_selected_notify(move |d| {
        let idx = d.selected() as usize;
        if let Some(val) = owned_opts.get(idx) {
            on_select(val.clone());
        }
    });

    row.append(&lbl);
    row.append(&dd);
    row
}

pub fn make_palette_card(
    p: &CuratedPalette,
    selected: bool,
    on_pick: impl Fn(String) + 'static,
) -> Button {
    let btn = Button::new();
    btn.add_css_class(if selected { "aether-btn-accent" } else { "aether-card" });

    let vbox = GtkBox::new(Orientation::Vertical, 6);
    let name = Label::new(Some(p.name));
    name.set_halign(Align::Start);
    name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    vbox.append(&name);

    let swatches = DrawingArea::new();
    swatches.set_content_width(140);
    swatches.set_content_height(22);
    let colors = [p.bg, p.surface, p.primary, p.secondary, p.tertiary, p.text];
    swatches.set_draw_func(move |_, cr, w, h| {
        let sw_w = (f64::from(w) - 10.0) / 6.0;
        for (i, hex) in colors.iter().enumerate() {
            let rgb = Rgb::from_hex(hex).unwrap_or(Rgb::new(128, 128, 128));
            let (r, g, b) = rgb.as_f64();
            let x = i as f64 * (sw_w + 2.0);
            rounded_rect_path(cr, x, 2.0, sw_w, f64::from(h) - 4.0, 5.0);
            cr.set_source_rgb(r, g, b);
            let _ = cr.fill();
        }
    });
    vbox.append(&swatches);
    btn.set_child(Some(&vbox));

    let id = p.id.to_string();
    btn.connect_clicked(move |_| on_pick(id.clone()));
    btn
}

pub fn draw_sparkline(
    cr: &Context,
    w: f64,
    h: f64,
    samples: &[f64],
    accent: Rgb,
    palette: &ResolvedPalette,
) {
    let (ar, ag, ab) = accent.as_f64();
    let (br, bg, bb) = palette.surface_interactive.as_f64();

    rounded_rect_path(cr, 0.0, 0.0, w, h, 8.0);
    cr.set_source_rgba(br, bg, bb, 0.30);
    let _ = cr.fill();

    if samples.len() < 2 {
        return;
    }

    let pad = 6.0;
    let uw = (w - pad * 2.0).max(1.0);
    let uh = (h - pad * 2.0).max(1.0);
    let step = uw / (samples.len() - 1) as f64;

    cr.new_path();
    for (i, &val) in samples.iter().enumerate() {
        let x = pad + i as f64 * step;
        let y = pad + uh * (1.0 - (val / 100.0).clamp(0.0, 1.0));
        if i == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    cr.set_source_rgba(ar, ag, ab, 0.94);
    cr.set_line_width(1.9);
    let _ = cr.stroke_preserve();

    cr.line_to(pad + uw, h - pad);
    cr.line_to(pad, h - pad);
    cr.close_path();
    let grad = cairo::LinearGradient::new(0.0, pad, 0.0, h - pad);
    grad.add_color_stop_rgba(0.0, ar, ag, ab, 0.28);
    grad.add_color_stop_rgba(1.0, ar, ag, ab, 0.02);
    let _ = cr.set_source(&grad);
    let _ = cr.fill();
}

pub fn draw_audio_spectrum(
    cr: &Context,
    w: f64,
    h: f64,
    bars: &[f64],
    style: &str,
    palette: &ResolvedPalette,
) {
    if style == "off" || bars.is_empty() || w <= 4.0 || h <= 4.0 {
        return;
    }
    let (pr, pg, pb) = palette.primary.as_f64();
    let (sr, sg, sb) = palette.secondary.as_f64();
    let n = bars.len();

    match style {
        "wave" => {
            let step = w / (n.saturating_sub(1).max(1)) as f64;
            cr.new_path();
            for (i, &v) in bars.iter().enumerate() {
                let x = i as f64 * step;
                let y = h * 0.5 - (v.clamp(0.0, 1.0) - 0.5) * h * 0.82;
                if i == 0 {
                    cr.move_to(x, y);
                } else {
                    cr.line_to(x, y);
                }
            }
            cr.set_source_rgba(pr, pg, pb, 0.92);
            cr.set_line_width(2.0);
            let _ = cr.stroke();
        }
        "dots" => {
            let slot = w / n as f64;
            for (i, &v) in bars.iter().enumerate() {
                let x = (i as f64 + 0.5) * slot;
                let y = h - 4.0 - v.clamp(0.0, 1.0) * (h - 8.0);
                let t = i as f64 / n.max(1) as f64;
                cr.set_source_rgba(
                    pr * (1.0 - t) + sr * t,
                    pg * (1.0 - t) + sg * t,
                    pb * (1.0 - t) + sb * t,
                    0.95,
                );
                cr.arc(x, y, 2.5, 0.0, PI * 2.0);
                let _ = cr.fill();
            }
        }
        "ring" => {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let base_r = w.min(h) * 0.26;
            cr.set_line_width(2.0);
            cr.set_line_cap(cairo::LineCap::Round);
            for (i, &v) in bars.iter().enumerate() {
                let ang = (i as f64 / n as f64) * PI * 2.0 - PI * 0.5;
                let len = base_r + v.clamp(0.0, 1.0) * (w.min(h) * 0.22);
                cr.set_source_rgba(pr, pg, pb, 0.90);
                cr.move_to(cx + ang.cos() * base_r, cy + ang.sin() * base_r);
                cr.line_to(cx + ang.cos() * len, cy + ang.sin() * len);
                let _ = cr.stroke();
            }
        }
        _ => {
            let gap = 2.5;
            let bw = ((w - gap * (n as f64 - 1.0)) / n as f64).max(2.0);
            for (i, &v) in bars.iter().enumerate() {
                let bh = (v.clamp(0.05, 1.0) * (h - 4.0)).max(3.0);
                let x = i as f64 * (bw + gap);
                let y = (h - bh) * 0.5;
                let t = i as f64 / n.max(1) as f64;
                cr.set_source_rgba(
                    pr * (1.0 - t) + sr * t,
                    pg * (1.0 - t) + sg * t,
                    pb * (1.0 - t) + sb * t,
                    0.94,
                );
                rounded_rect_path(cr, x, y, bw, bh, bw * 0.45);
                let _ = cr.fill();
            }
        }
    }
}

pub fn make_cursor_preview_drawing(
    palette: Rc<RefCell<ResolvedPalette>>,
    size_px: i32,
) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(220);
    area.set_content_height(46);
    area.set_draw_func(move |_, cr, w, h| {
        let p = palette.borrow();
        let (tr, tg, tb) = p.text_primary.as_f64();
        let (pr, pg, pb) = p.primary.as_f64();
        let scale = (f64::from(size_px) / 24.0).clamp(0.7, 1.6);
        let states = ["Default", "Pointer", "Text", "Resize", "Grab"];
        let slot = f64::from(w) / states.len() as f64;
        for (i, name) in states.iter().enumerate() {
            let cx = slot * (i as f64 + 0.5);
            let cy = f64::from(h) * 0.38;
            cr.set_line_width(1.6);
            cr.set_source_rgba(tr, tg, tb, 0.92);
            match i {
                0 => {
                    // Pointer arrow
                    cr.new_path();
                    cr.move_to(cx - 5.0 * scale, cy - 8.0 * scale);
                    cr.line_to(cx - 5.0 * scale, cy + 7.0 * scale);
                    cr.line_to(cx - 1.0 * scale, cy + 3.0 * scale);
                    cr.line_to(cx + 5.0 * scale, cy + 3.0 * scale);
                    cr.close_path();
                    let _ = cr.fill_preserve();
                    cr.set_source_rgba(pr, pg, pb, 0.95);
                    let _ = cr.stroke();
                }
                1 => {
                    // Hand/link ring
                    cr.set_source_rgba(pr, pg, pb, 0.92);
                    cr.new_sub_path();
                    cr.arc(cx, cy, 5.5 * scale, 0.0, PI * 2.0);
                    let _ = cr.stroke();
                    cr.new_sub_path();
                    cr.arc(cx, cy, 2.0 * scale, 0.0, PI * 2.0);
                    let _ = cr.fill();
                }
                2 => {
                    // I-beam text cursor
                    cr.move_to(cx - 3.5 * scale, cy - 7.0 * scale);
                    cr.line_to(cx + 3.5 * scale, cy - 7.0 * scale);
                    cr.move_to(cx, cy - 7.0 * scale);
                    cr.line_to(cx, cy + 7.0 * scale);
                    cr.move_to(cx - 3.5 * scale, cy + 7.0 * scale);
                    cr.line_to(cx + 3.5 * scale, cy + 7.0 * scale);
                    let _ = cr.stroke();
                }
                3 => {
                    // Horizontal resize arrows
                    cr.move_to(cx - 7.0 * scale, cy);
                    cr.line_to(cx + 7.0 * scale, cy);
                    cr.move_to(cx - 4.0 * scale, cy - 3.5 * scale);
                    cr.line_to(cx - 7.5 * scale, cy);
                    cr.line_to(cx - 4.0 * scale, cy + 3.5 * scale);
                    cr.move_to(cx + 4.0 * scale, cy - 3.5 * scale);
                    cr.line_to(cx + 7.5 * scale, cy);
                    cr.line_to(cx + 4.0 * scale, cy + 3.5 * scale);
                    let _ = cr.stroke();
                }
                _ => {
                    // Grab open circle
                    rounded_rect_path(
                        cr,
                        cx - 5.5 * scale,
                        cy - 5.5 * scale,
                        11.0 * scale,
                        11.0 * scale,
                        3.5,
                    );
                    let _ = cr.stroke();
                }
            }
            cr.select_font_face("Inter", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
            cr.set_font_size(9.5);
            cr.set_source_rgba(tr, tg, tb, 0.62);
            if let Ok(ext) = cr.text_extents(name) {
                cr.move_to(cx - ext.width() * 0.5, f64::from(h) - 4.0);
                let _ = cr.show_text(name);
            }
        }
    });
    area
}
