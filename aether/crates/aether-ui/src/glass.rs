use aether_core::color::{ResolvedPalette, Rgb};
use aether_core::config::AetherConfig;
use cairo::{Context, LinearGradient, RadialGradient};
use std::f64::consts::FRAC_PI_2;

pub fn concentric_radius(outer: f64, padding: f64) -> f64 {
    (outer - padding).max(4.0)
}

pub fn rounded_rect_path(cr: &Context, x: f64, y: f64, w: f64, h: f64, radius: f64) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, FRAC_PI_2, std::f64::consts::PI);
    cr.arc(
        x + r,
        y + r,
        r,
        std::f64::consts::PI,
        std::f64::consts::PI + FRAC_PI_2,
    );
    cr.close_path();
}

pub struct GlassRenderParams<'a> {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub radius: f64,
    pub cfg: &'a AetherConfig,
    pub palette: &'a ResolvedPalette,
    pub pointer: Option<(f64, f64)>,
    pub elevated: bool,
}

/// Renders macOS-grade Liquid Glass optics: luminance-tinted frosted fill,
/// subtle refractive inner lens band, 1px specular top rim, and pointer sheen.
pub fn draw_liquid_glass_panel(cr: &Context, params: &GlassRenderParams<'_>) {
    let (x, y, w, h) = (params.x, params.y, params.w, params.h);
    if w <= 2.0 || h <= 2.0 {
        return;
    }
    let radius = params.radius;
    let p = params.palette;
    let g = &params.cfg.glass;
    let style = params.cfg.theme.style.as_str();
    let is_light = p.mode == "light";

    let base_rgb = match style {
        "oled-contrast" => Rgb::new(4, 4, 6),
        "editorial-matte" => p.surface_base,
        _ => {
            if params.elevated {
                p.surface_raised
            } else {
                p.surface_base
            }
        }
    };

    let base_alpha = match style {
        "oled-contrast" => 0.96,
        "editorial-matte" => 0.94,
        "frosted-crystal" => (g.translucency * 0.88).clamp(0.45, 0.92),
        "translucent-clean" => (g.translucency * 0.78).clamp(0.38, 0.86),
        _ => g.translucency.clamp(0.48, 0.95),
    };

    // Adaptive luminance tint gently shifts glass density against bright or dark wallpapers.
    let lum_shift = if g.adaptive_luminance_tint && !is_light {
        ((p.wallpaper_luminance - 0.35) * 0.10).clamp(-0.04, 0.08)
    } else {
        0.0
    };
    let fill_alpha = (base_alpha + lum_shift).clamp(0.40, 0.97);

    let _ = cr.save();
    rounded_rect_path(cr, x, y, w, h, radius);
    cr.clip();

    // 1. Multi-layer frosted body gradient.
    let (br, bg, bb) = base_rgb.as_f64();
    let (pr, pg, pb) = p.primary.as_f64();
    let grad = LinearGradient::new(x, y, x, y + h);
    let top_tint = if is_light { 0.08 } else { 0.05 };
    grad.add_color_stop_rgba(
        0.0,
        (br * (1.0 - top_tint) + pr * top_tint).clamp(0.0, 1.0),
        (bg * (1.0 - top_tint) + pg * top_tint).clamp(0.0, 1.0),
        (bb * (1.0 - top_tint) + pb * top_tint).clamp(0.0, 1.0),
        fill_alpha,
    );
    grad.add_color_stop_rgba(1.0, br, bg, bb, (fill_alpha + 0.05).min(0.98));
    let _ = cr.set_source(&grad);
    let _ = cr.paint();

    // 2. Refractive upper lens band catching ambient light across glass curve.
    if style != "editorial-matte" && style != "oled-contrast" && g.refraction_thickness > 0.05 {
        let lens_h = (h * 0.42).clamp(14.0, 56.0);
        let lens = LinearGradient::new(x, y, x, y + lens_h);
        let hi_alpha = (g.specular_rim * 0.32 * (g.refraction_thickness / 1.5)).clamp(0.0, 0.18);
        if is_light {
            lens.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, hi_alpha * 1.4);
            lens.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        } else {
            lens.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, hi_alpha);
            lens.add_color_stop_rgba(0.45, 0.92, 0.95, 1.0, hi_alpha * 0.25);
            lens.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        }
        let _ = cr.set_source(&lens);
        cr.rectangle(x, y, w, lens_h);
        let _ = cr.fill();
    }

    // 3. Pointer-reactive specular sheen (cheap radial gradient anchored to pointer).
    if g.pointer_sheen
        && let Some((px, py)) = params.pointer
    {
        let rad = w.max(h).clamp(120.0, 320.0) * 0.55;
        let sheen = RadialGradient::new(px, py, 2.0, px, py, rad);
        let sheen_alpha = (g.specular_rim * 0.28).clamp(0.02, 0.14);
        sheen.add_color_stop_rgba(0.0, pr * 0.45 + 0.55, pg * 0.45 + 0.55, pb * 0.45 + 0.55, sheen_alpha);
        sheen.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        let _ = cr.set_source(&sheen);
        let _ = cr.paint();
    }

    let _ = cr.restore();

    // 4. Crisp 1px outer hairline border + specular top rim.
    let _ = cr.save();
    let rim_alpha = (g.specular_rim * 0.95).clamp(0.08, 0.42);
    let border_grad = LinearGradient::new(x, y, x, y + h);
    if is_light {
        border_grad.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, (rim_alpha * 1.6).min(0.75));
        border_grad.add_color_stop_rgba(0.35, 0.0, 0.0, 0.0, 0.08);
        border_grad.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.13);
    } else {
        border_grad.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, rim_alpha);
        border_grad.add_color_stop_rgba(0.28, 1.0, 1.0, 1.0, rim_alpha * 0.35);
        border_grad.add_color_stop_rgba(1.0, pr * 0.35 + 0.65, pg * 0.35 + 0.65, pb * 0.35 + 0.65, rim_alpha * 0.22);
    }
    rounded_rect_path(cr, x + 0.5, y + 0.5, w - 1.0, h - 1.0, radius);
    let _ = cr.set_source(&border_grad);
    cr.set_line_width(1.0);
    let _ = cr.stroke();
    let _ = cr.restore();
}

pub fn build_shell_css(cfg: &AetherConfig, p: &ResolvedPalette) -> String {
    let scale = cfg.typography.ui_scale.clamp(0.85, 1.25);
    let base_pt = (13.0 * scale).round();
    let small_pt = (11.5 * scale).round();
    let title_pt = (16.0 * scale).round();
    let hero_pt = (22.0 * scale).round();
    let outer_r = cfg.theme.corner_radius.clamp(6, 26);
    let inner_r = (outer_r - 6).max(6);
    let pill_r = (outer_r - 4).max(8);

    let is_light = p.mode == "light";
    let surface_alpha = match cfg.theme.style.as_str() {
        "oled-contrast" => 0.96,
        "editorial-matte" => 0.94,
        "frosted-crystal" => (cfg.glass.translucency * 0.85).clamp(0.48, 0.90),
        _ => cfg.glass.translucency.clamp(0.55, 0.94),
    };
    let card_alpha = (surface_alpha * 0.68).clamp(0.32, 0.88);
    let rim_color = if is_light {
        "rgba(0, 0, 0, 0.10)"
    } else {
        "rgba(255, 255, 255, 0.14)"
    };
    let top_rim = if is_light {
        "rgba(255, 255, 255, 0.72)"
    } else {
        "rgba(255, 255, 255, 0.24)"
    };
    let hover_bg = if is_light {
        "rgba(0, 0, 0, 0.06)"
    } else {
        "rgba(255, 255, 255, 0.09)"
    };

    let tnum_rule = if cfg.typography.tabular_numerals {
        "font-feature-settings: \"tnum\" 1;"
    } else {
        ""
    };

    format!(
        r#"
window, .aether-transparent {{
    background-color: transparent;
    color: {text_primary};
    font-family: "{ui_font}", "Inter", sans-serif;
    font-size: {base_pt}px;
}}

.aether-mono {{
    font-family: "{mono_font}", "JetBrainsMono Nerd Font", monospace;
    {tnum_rule}
}}

.aether-tnum {{
    {tnum_rule}
}}

.aether-bar-pill {{
    background-color: {pill_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {pill_r}px;
    padding: 0px 9px;
    min-height: 26px;
    color: {text_primary};
}}

.aether-bar-pill:hover {{
    background-color: {pill_hover};
}}

.aether-bar-pill-active {{
    background-color: {primary_soft};
    border: 1px solid {primary_border};
    border-radius: {pill_r}px;
    padding: 0px 9px;
    min-height: 26px;
    color: {text_primary};
}}

.aether-ws-container {{
    background-color: {ws_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {pill_r}px;
    padding: 0px 4px;
    min-height: 26px;
}}

.aether-dropdown-glass {{
    background-color: {panel_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {outer_r}px;
    box-shadow: inset 0 1px 0 {top_rim};
}}

.aether-ws-pill {{
    background-color: transparent;
    border-radius: {inner_r}px;
    padding: 2px 9px;
    min-height: 22px;
    color: {text_secondary};
    font-weight: 600;
    font-size: {small_pt}px;
    {tnum_rule}
}}

.aether-ws-pill:hover {{
    background-color: {hover_bg};
    color: {text_primary};
}}

.aether-ws-pill-active {{
    background-color: {primary};
    color: {on_primary};
    border-radius: {inner_r}px;
    padding: 2px 11px;
    min-height: 22px;
    font-weight: 700;
    font-size: {small_pt}px;
    {tnum_rule}
}}

.aether-card {{
    background-color: {card_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {inner_r}px;
    padding: 12px;
}}

.aether-panel-surface {{
    background-color: {panel_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {outer_r}px;
    padding: 16px;
}}

.aether-settings-window {{
    background-color: {settings_bg};
    color: {text_primary};
}}

.aether-sidebar {{
    background-color: {sidebar_bg};
    border-right: 1px solid {rim_color};
    padding: 12px;
}}

.aether-nav-btn {{
    background-color: transparent;
    border: none;
    border-radius: {inner_r}px;
    padding: 8px 12px;
    color: {text_secondary};
    font-weight: 500;
}}

.aether-nav-btn:hover {{
    background-color: {hover_bg};
    color: {text_primary};
}}

.aether-nav-btn-active {{
    background-color: {primary_soft};
    border: 1px solid {primary_border};
    border-radius: {inner_r}px;
    padding: 8px 12px;
    color: {text_primary};
    font-weight: 600;
}}

.aether-btn {{
    background-color: {btn_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {inner_r}px;
    padding: 6px 12px;
    color: {text_primary};
    font-weight: 500;
}}

.aether-btn:hover {{
    background-color: {hover_bg};
}}

.aether-btn-accent {{
    background-color: {primary};
    border: 1px solid {primary};
    border-radius: {inner_r}px;
    padding: 6px 14px;
    color: {on_primary};
    font-weight: 600;
}}

.aether-btn-danger {{
    background-color: rgba(238, 92, 108, 0.20);
    border: 1px solid rgba(238, 92, 108, 0.45);
    border-radius: {inner_r}px;
    padding: 4px 10px;
    color: {error};
    font-weight: 600;
}}

.aether-title {{
    font-size: {title_pt}px;
    font-weight: 700;
    color: {text_primary};
}}

.aether-hero {{
    font-size: {hero_pt}px;
    font-weight: 700;
    color: {text_primary};
}}

.aether-muted {{
    font-size: {small_pt}px;
    color: {text_muted};
}}

.aether-secondary {{
    font-size: {small_pt}px;
    color: {text_secondary};
}}

.aether-badge {{
    background-color: {primary_soft};
    border: 1px solid {primary_border};
    border-radius: 999px;
    padding: 2px 8px;
    font-size: 11px;
    font-weight: 600;
    color: {primary};
}}

.aether-recording-pill {{
    background-color: rgba(238, 92, 108, 0.25);
    border: 1px solid rgba(238, 92, 108, 0.72);
    border-radius: 999px;
    padding: 2px 8px;
    color: #ff6b7b;
    font-weight: 700;
    font-size: 11px;
}}

entry, spinbutton {{
    background-color: {input_bg};
    border: 1px solid {rim_color};
    border-radius: {inner_r}px;
    padding: 6px 10px;
    color: {text_primary};
}}

entry:focus {{
    border-color: {primary};
}}

scale trough {{
    background-color: {trough_bg};
    border-radius: 999px;
    min-height: 6px;
}}

scale highlight {{
    background-color: {primary};
    border-radius: 999px;
}}

scale slider {{
    background-color: {text_primary};
    border: 2px solid {primary};
    border-radius: 999px;
    min-width: 14px;
    min-height: 14px;
}}

switch {{
    background-color: {trough_bg};
    border-radius: 999px;
    min-width: 40px;
    min-height: 22px;
}}

switch:checked {{
    background-color: {primary};
}}

switch slider {{
    background-color: #ffffff;
    border-radius: 999px;
    min-width: 16px;
    min-height: 16px;
    margin: 2px;
}}

.aether-dock-item {{
    background-color: transparent;
    border: 1px solid transparent;
    border-radius: {inner_r}px;
    padding: 4px;
}}

.aether-dock-item:hover {{
    background-color: {hover_bg};
    border-color: {rim_color};
}}

.aether-dock-dot {{
    background-color: {primary};
    border-radius: 999px;
    min-width: 5px;
    min-height: 5px;
}}

.aether-toast {{
    background-color: {panel_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: {outer_r}px;
    padding: 12px 14px;
}}

.aether-toast-critical {{
    border-color: {error};
}}

.aether-osd {{
    background-color: {panel_bg};
    border: 1px solid {rim_color};
    border-top-color: {top_rim};
    border-radius: 999px;
    padding: 10px 18px;
}}
"#,
        text_primary = p.text_primary.to_hex(),
        text_secondary = p.text_secondary.to_hex(),
        text_muted = p.text_muted.to_hex(),
        primary = p.primary.to_hex(),
        on_primary = p.on_primary.to_hex(),
        error = p.error.to_hex(),
        ui_font = cfg.typography.ui_font,
        mono_font = cfg.typography.mono_font,
        base_pt = base_pt,
        small_pt = small_pt,
        title_pt = title_pt,
        hero_pt = hero_pt,
        outer_r = outer_r,
        inner_r = inner_r,
        pill_r = pill_r,
        tnum_rule = tnum_rule,
        rim_color = rim_color,
        top_rim = top_rim,
        hover_bg = hover_bg,
        pill_bg = p.surface_raised.to_rgba_css(0.42),
        pill_hover = p.surface_interactive.to_rgba_css(0.58),
        ws_bg = p.surface_raised.to_rgba_css(0.38),
        primary_soft = p.primary.to_rgba_css(0.22),
        primary_border = p.primary.to_rgba_css(0.52),
        card_bg = p.surface_raised.to_rgba_css(card_alpha),
        panel_bg = p.surface_base.to_rgba_css(surface_alpha),
        settings_bg = p.bg.to_rgba_css(0.95),
        sidebar_bg = p.surface_base.to_rgba_css(0.96),
        btn_bg = p.surface_interactive.to_rgba_css(0.45),
        input_bg = p.surface_base.to_rgba_css(0.70),
        trough_bg = p.surface_interactive.to_rgba_css(0.62),
    )
}
