use aether_core::color::{ResolvedPalette, Rgb};
use cairo::Context;
use std::f64::consts::PI;

use crate::glass::rounded_rect_path;

/// Renders the modern sleek rounded-capsule battery icon in one of 4 styles:
/// `filled`, `percentage-inside`, `minimal`, or `ring`, with smooth dynamic fill,
/// low-power amber/red states, and a crisp charging bolt overlay.
pub fn draw_battery_icon(
    cr: &Context,
    size: (f64, f64),
    percent: f64,
    charging: bool,
    style: &str,
    stroke: f64,
    palette: &ResolvedPalette,
) {
    let (w, h) = size;
    let pct = percent.clamp(0.0, 100.0);
    let fill_rgb = if charging {
        palette.success
    } else if pct <= 14.0 {
        palette.error
    } else if pct <= 26.0 {
        palette.warning
    } else {
        palette.primary
    };
    let (fr, fg, fb) = fill_rgb.as_f64();
    let (tr, tg, tb) = palette.text_primary.as_f64();

    if style == "ring" {
        let cx = w * 0.5;
        let cy = h * 0.5;
        let r = (w.min(h) * 0.5 - stroke - 1.0).max(4.0);
        cr.set_line_width(stroke.max(2.0));
        cr.set_source_rgba(tr, tg, tb, 0.22);
        cr.arc(cx, cy, r, 0.0, PI * 2.0);
        let _ = cr.stroke();

        cr.set_source_rgba(fr, fg, fb, 0.96);
        let start = -PI * 0.5;
        let end = start + (pct / 100.0) * PI * 2.0;
        cr.arc(cx, cy, r, start, end);
        let _ = cr.stroke();

        if charging {
            draw_bolt(cr, cx, cy, r * 0.65, palette.text_primary);
        }
        return;
    }

    let cap_w = 2.6;
    let body_w = (w - cap_w - 3.0).max(16.0);
    let body_h = (h - 4.0).clamp(11.0, 16.0);
    let bx = 1.0;
    let by = (h - body_h) * 0.5;
    let radius = (body_h * 0.36).clamp(3.0, 6.0);

    // Subtle capsule backdrop
    rounded_rect_path(cr, bx, by, body_w, body_h, radius);
    cr.set_source_rgba(tr, tg, tb, if style == "minimal" { 0.08 } else { 0.14 });
    let _ = cr.fill();

    // Dynamic rounded fill bar inset cleanly inside capsule
    let pad = if style == "percentage-inside" { 1.4 } else { 2.0 };
    let inner_max_w = (body_w - pad * 2.0).max(2.0);
    let inner_h = (body_h - pad * 2.0).max(4.0);
    let fill_w = (inner_max_w * (pct / 100.0)).max(if pct > 0.0 { 3.0 } else { 0.0 });
    if fill_w > 0.5 {
        rounded_rect_path(cr, bx + pad, by + pad, fill_w, inner_h, (radius - 1.5).max(2.0));
        let alpha = if style == "percentage-inside" { 0.82 } else { 0.96 };
        cr.set_source_rgba(fr, fg, fb, alpha);
        let _ = cr.fill();
    }

    // Crisp outer capsule stroke
    rounded_rect_path(cr, bx + 0.5, by + 0.5, body_w - 1.0, body_h - 1.0, radius);
    cr.set_line_width(stroke.clamp(1.1, 2.2));
    cr.set_source_rgba(tr, tg, tb, 0.78);
    let _ = cr.stroke();

    // Rounded positive terminal nub
    let nub_h = body_h * 0.38;
    let nub_y = by + (body_h - nub_h) * 0.5;
    rounded_rect_path(cr, bx + body_w + 1.2, nub_y, cap_w - 0.6, nub_h, 1.2);
    cr.set_source_rgba(tr, tg, tb, 0.72);
    let _ = cr.fill();

    if style == "percentage-inside" {
        let label = format!("{}", pct.round() as u32);
        cr.select_font_face("Inter", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size((body_h * 0.62).clamp(8.5, 10.5));
        if let Ok(ext) = cr.text_extents(&label) {
            let tx = bx + (body_w - ext.width()) * 0.5 - ext.x_bearing();
            let ty = by + (body_h - ext.height()) * 0.5 - ext.y_bearing();
            cr.set_source_rgba(tr, tg, tb, 0.96);
            cr.move_to(tx, ty);
            let _ = cr.show_text(&label);
        }
    } else if charging {
        draw_bolt(cr, bx + body_w * 0.5, by + body_h * 0.5, body_h * 0.36, palette.text_primary);
    }
}

fn draw_bolt(cr: &Context, cx: f64, cy: f64, s: f64, color: Rgb) {
    let (r, g, b) = color.as_f64();
    cr.new_path();
    cr.move_to(cx + s * 0.12, cy - s * 0.95);
    cr.line_to(cx - s * 0.55, cy + s * 0.08);
    cr.line_to(cx + s * 0.02, cy + s * 0.08);
    cr.line_to(cx - s * 0.16, cy + s * 0.95);
    cr.line_to(cx + s * 0.55, cy - s * 0.10);
    cr.line_to(cx - s * 0.02, cy - s * 0.10);
    cr.close_path();
    cr.set_source_rgba(r, g, b, 0.96);
    let _ = cr.fill();
}

pub fn draw_wifi_icon(
    cr: &Context,
    w: f64,
    h: f64,
    enabled: bool,
    signal: u8,
    stroke: f64,
    palette: &ResolvedPalette,
) {
    let cx = w * 0.5;
    let cy = h * 0.74;
    let (tr, tg, tb) = palette.text_primary.as_f64();
    let (pr, pg, pb) = palette.primary.as_f64();
    cr.set_line_width(stroke.clamp(1.3, 2.0));
    cr.set_line_cap(cairo::LineCap::Round);

    let level = if !enabled {
        0
    } else if signal >= 72 {
        3
    } else if signal >= 38 {
        2
    } else if signal > 0 {
        1
    } else {
        0
    };

    let step = h.min(w) * 0.165;
    for idx in 1..=3 {
        let radius = step * f64::from(idx) + 0.6;
        if idx <= level {
            cr.set_source_rgba(pr, pg, pb, 0.96);
        } else {
            cr.set_source_rgba(tr, tg, tb, 0.28);
        }
        cr.new_sub_path();
        cr.arc(cx, cy, radius, -PI * 0.75, -PI * 0.25);
        let _ = cr.stroke();
    }

    if enabled && level > 0 {
        cr.set_source_rgba(pr, pg, pb, 0.98);
    } else {
        cr.set_source_rgba(tr, tg, tb, 0.45);
    }
    cr.new_sub_path();
    cr.arc(cx, cy, 1.5, 0.0, PI * 2.0);
    let _ = cr.fill();

    if !enabled {
        let (er, eg, eb) = palette.error.as_f64();
        cr.set_source_rgba(er, eg, eb, 0.90);
        cr.move_to(w * 0.22, h * 0.22);
        cr.line_to(w * 0.78, h * 0.78);
        let _ = cr.stroke();
    }
}

pub fn draw_volume_icon(
    cr: &Context,
    w: f64,
    h: f64,
    volume: f64,
    muted: bool,
    stroke: f64,
    palette: &ResolvedPalette,
) {
    let (tr, tg, tb) = palette.text_primary.as_f64();
    let (pr, pg, pb) = palette.primary.as_f64();
    cr.set_line_width(stroke.clamp(1.3, 2.2));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);

    // Rounded speaker cone
    cr.set_source_rgba(tr, tg, tb, if muted { 0.45 } else { 0.92 });
    cr.new_path();
    cr.move_to(w * 0.16, h * 0.38);
    cr.line_to(w * 0.32, h * 0.38);
    cr.line_to(w * 0.50, h * 0.22);
    cr.line_to(w * 0.50, h * 0.78);
    cr.line_to(w * 0.32, h * 0.62);
    cr.line_to(w * 0.16, h * 0.62);
    cr.close_path();
    let _ = cr.fill();

    if muted || volume < 1.0 {
        let (er, eg, eb) = palette.error.as_f64();
        cr.set_source_rgba(er, eg, eb, 0.92);
        cr.move_to(w * 0.62, h * 0.36);
        cr.line_to(w * 0.84, h * 0.64);
        cr.move_to(w * 0.84, h * 0.36);
        cr.line_to(w * 0.62, h * 0.64);
        let _ = cr.stroke();
        return;
    }

    let waves = if volume >= 55.0 { 2 } else { 1 };
    for idx in 1..=2 {
        let r = w * 0.12 * f64::from(idx) + 1.5;
        if idx <= waves {
            cr.set_source_rgba(pr, pg, pb, 0.95);
        } else {
            cr.set_source_rgba(tr, tg, tb, 0.25);
        }
        cr.new_sub_path();
        cr.arc(w * 0.52, h * 0.50, r, -PI * 0.32, PI * 0.32);
        let _ = cr.stroke();
    }
}

pub fn draw_bell_icon(
    cr: &Context,
    w: f64,
    h: f64,
    unread_count: usize,
    dnd: bool,
    stroke: f64,
    palette: &ResolvedPalette,
) {
    let (tr, tg, tb) = palette.text_primary.as_f64();
    let (pr, pg, pb) = palette.primary.as_f64();
    cr.set_line_width(stroke.clamp(1.3, 2.0));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);

    cr.set_source_rgba(tr, tg, tb, if dnd { 0.45 } else { 0.90 });
    cr.new_path();
    cr.arc(w * 0.5, h * 0.42, w * 0.24, PI, 0.0);
    cr.line_to(w * 0.78, h * 0.68);
    cr.line_to(w * 0.22, h * 0.68);
    cr.close_path();
    let _ = cr.stroke();

    cr.new_sub_path();
    cr.arc(w * 0.5, h * 0.77, w * 0.09, 0.0, PI);
    let _ = cr.stroke();

    if dnd {
        let (er, eg, eb) = palette.error.as_f64();
        cr.set_source_rgba(er, eg, eb, 0.92);
        cr.move_to(w * 0.2, h * 0.2);
        cr.line_to(w * 0.8, h * 0.8);
        let _ = cr.stroke();
    } else if unread_count > 0 {
        cr.set_source_rgba(pr, pg, pb, 0.98);
        cr.arc(w * 0.76, h * 0.26, 3.0, 0.0, PI * 2.0);
        let _ = cr.fill();
    }
}

pub fn draw_control_sliders_icon(
    cr: &Context,
    w: f64,
    h: f64,
    active: bool,
    stroke: f64,
    palette: &ResolvedPalette,
) {
    let (r, g, b) = if active {
        palette.primary.as_f64()
    } else {
        palette.text_primary.as_f64()
    };
    cr.set_line_width(stroke.clamp(1.4, 2.0));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_source_rgba(r, g, b, 0.92);

    let y1 = h * 0.34;
    let y2 = h * 0.66;
    cr.move_to(w * 0.18, y1);
    cr.line_to(w * 0.82, y1);
    cr.move_to(w * 0.18, y2);
    cr.line_to(w * 0.82, y2);
    let _ = cr.stroke();

    cr.arc(w * 0.36, y1, 2.6, 0.0, PI * 2.0);
    let _ = cr.fill();
    cr.arc(w * 0.64, y2, 2.6, 0.0, PI * 2.0);
    let _ = cr.fill();
}

pub fn draw_aether_mark(cr: &Context, w: f64, h: f64, palette: &ResolvedPalette) {
    let (pr, pg, pb) = palette.primary.as_f64();
    let (sr, sg, sb) = palette.secondary.as_f64();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let r = w.min(h) * 0.36;

    cr.set_line_width(1.9);
    cr.set_source_rgba(pr, pg, pb, 0.96);
    cr.arc(cx, cy, r, 0.0, PI * 2.0);
    let _ = cr.stroke();

    cr.set_source_rgba(sr, sg, sb, 0.92);
    cr.move_to(cx, cy - r * 0.65);
    cr.line_to(cx + r * 0.55, cy + r * 0.55);
    cr.line_to(cx, cy + r * 0.18);
    cr.line_to(cx - r * 0.55, cy + r * 0.55);
    cr.close_path();
    let _ = cr.fill();
}

pub fn draw_app_badge_dot(cr: &Context, w: f64, h: f64, class_name: &str, active_ws: bool, palette: &ResolvedPalette) {
    let lc = class_name.to_ascii_lowercase();
    let color = if active_ws {
        palette.on_primary
    } else if lc.contains("kitty") || lc.contains("ghostty") || lc.contains("term") {
        palette.success
    } else if lc.contains("firefox") || lc.contains("zen") || lc.contains("chromium") || lc.contains("brave") {
        palette.secondary
    } else if lc.contains("code") || lc.contains("antigravity") || lc.contains("nvim") {
        palette.primary
    } else if lc.contains("spotify") || lc.contains("music") || lc.contains("mpv") {
        palette.tertiary
    } else {
        palette.text_secondary
    };
    let (r, g, b) = color.as_f64();
    let cx = w * 0.5;
    let cy = h * 0.5;

    cr.set_line_width(1.4);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    cr.set_source_rgba(r, g, b, 0.94);

    if lc.contains("kitty") || lc.contains("ghostty") || lc.contains("alacritty") || lc.contains("foot") {
        // Terminal prompt chevron >_
        cr.move_to(w * 0.22, h * 0.30);
        cr.line_to(w * 0.48, h * 0.50);
        cr.line_to(w * 0.22, h * 0.70);
        cr.move_to(w * 0.54, h * 0.70);
        cr.line_to(w * 0.80, h * 0.70);
        let _ = cr.stroke();
    } else if lc.contains("firefox") || lc.contains("chromium") || lc.contains("brave") || lc.contains("zen") {
        // Browser globe circle
        cr.arc(cx, cy, w * 0.30, 0.0, PI * 2.0);
        let _ = cr.stroke();
        cr.move_to(cx - w * 0.28, cy);
        cr.line_to(cx + w * 0.28, cy);
        let _ = cr.stroke();
    } else if lc.contains("code") || lc.contains("antigravity") {
        // Code angle brackets <>
        cr.move_to(w * 0.42, h * 0.28);
        cr.line_to(w * 0.20, h * 0.50);
        cr.line_to(w * 0.42, h * 0.72);
        cr.move_to(w * 0.58, h * 0.28);
        cr.line_to(w * 0.80, h * 0.50);
        cr.line_to(w * 0.58, h * 0.72);
        let _ = cr.stroke();
    } else if lc.contains("thunar") || lc.contains("nautilus") || lc.contains("dolphin") {
        // Folder glyph
        rounded_rect_path(cr, w * 0.18, h * 0.30, w * 0.64, h * 0.44, 2.0);
        let _ = cr.stroke();
    } else {
        // Rounded window glyph
        rounded_rect_path(cr, w * 0.22, h * 0.22, w * 0.56, h * 0.56, 2.5);
        let _ = cr.stroke();
    }
}
