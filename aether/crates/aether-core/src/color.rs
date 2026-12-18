use image::GenericImageView;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::config::AetherConfig;
use crate::{aether_state_dir, config_root};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let clean = hex.trim().trim_start_matches('#');
        if clean.len() < 6 {
            return None;
        }
        let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
        let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
        let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn to_bare_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn to_rgba_css(self, alpha: f64) -> String {
        format!(
            "rgba({}, {}, {}, {:.3})",
            self.r,
            self.g,
            self.b,
            alpha.clamp(0.0, 1.0)
        )
    }

    pub fn to_hypr_rgba(self, alpha: u8) -> String {
        format!("rgba({:02x}{:02x}{:02x}{:02x})", self.r, self.g, self.b, alpha)
    }

    pub fn as_f64(self) -> (f64, f64, f64) {
        (
            f64::from(self.r) / 255.0,
            f64::from(self.g) / 255.0,
            f64::from(self.b) / 255.0,
        )
    }

    pub fn to_hsl(self) -> (f64, f64, f64) {
        let (r, g, b) = self.as_f64();
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) * 0.5;
        let d = max - min;
        if d.abs() < 1e-6 {
            return (0.0, 0.0, l * 100.0);
        }
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - r).abs() < 1e-6 {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() < 1e-6 {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
        (h, s * 100.0, l * 100.0)
    }

    pub fn mix(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let lerp = |a: u8, b: u8| -> u8 {
            (f64::from(a) * (1.0 - t) + f64::from(b) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::new(
            lerp(self.r, other.r),
            lerp(self.g, other.g),
            lerp(self.b, other.b),
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let r = srgb_to_linear(f64::from(rgb.r) / 255.0);
    let g = srgb_to_linear(f64::from(rgb.g) / 255.0);
    let b = srgb_to_linear(f64::from(rgb.b) / 255.0);

    let l_ = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m_ = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s_ = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();

    let l = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_;
    let a = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
    let bk = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;

    let c = (a * a + bk * bk).sqrt();
    let mut h = bk.atan2(a).to_degrees();
    if h < 0.0 {
        h += 360.0;
    }
    Oklch { l, c, h }
}

pub fn oklch_to_rgb(ok: Oklch) -> Rgb {
    let hr = ok.h.to_radians();
    let a = ok.c * hr.cos();
    let bk = ok.c * hr.sin();

    let l_ = ok.l + 0.3963377774 * a + 0.2158037573 * bk;
    let m_ = ok.l - 0.1055613458 * a - 0.0638541728 * bk;
    let s_ = ok.l - 0.0894841775 * a - 1.2914855480 * bk;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;

    Rgb::new(
        (linear_to_srgb(r) * 255.0).round().clamp(0.0, 255.0) as u8,
        (linear_to_srgb(g) * 255.0).round().clamp(0.0, 255.0) as u8,
        (linear_to_srgb(b) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedPalette {
    pub name: String,
    pub mode: String,
    pub wallpaper_path: String,
    pub wallpaper_luminance: f64,
    pub bg: Rgb,
    pub surface_base: Rgb,
    pub surface_raised: Rgb,
    pub surface_overlay: Rgb,
    pub surface_interactive: Rgb,
    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub text_muted: Rgb,
    pub primary: Rgb,
    pub on_primary: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
    pub border: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
    pub error: Rgb,
}

#[derive(Debug, Clone)]
pub struct CuratedPalette {
    pub id: &'static str,
    pub name: &'static str,
    pub is_light: bool,
    pub bg: &'static str,
    pub surface: &'static str,
    pub text: &'static str,
    pub primary: &'static str,
    pub secondary: &'static str,
    pub tertiary: &'static str,
}

pub const CURATED_PALETTES: &[CuratedPalette] = &[
    CuratedPalette {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        is_light: false,
        bg: "#1e1e2e",
        surface: "#28283c",
        text: "#cdd6f4",
        primary: "#cba6f7",
        secondary: "#89b4fa",
        tertiary: "#f5c2e7",
    },
    CuratedPalette {
        id: "catppuccin-macchiato",
        name: "Catppuccin Macchiato",
        is_light: false,
        bg: "#24273a",
        surface: "#30344b",
        text: "#cad3f5",
        primary: "#c6a0f6",
        secondary: "#8aadf4",
        tertiary: "#f5bde6",
    },
    CuratedPalette {
        id: "catppuccin-frappe",
        name: "Catppuccin Frappe",
        is_light: false,
        bg: "#303446",
        surface: "#3b4056",
        text: "#c6d0f5",
        primary: "#ca9ee6",
        secondary: "#8caaee",
        tertiary: "#f4b8e4",
    },
    CuratedPalette {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        is_light: true,
        bg: "#eff1f5",
        surface: "#e6e9ef",
        text: "#4c4f69",
        primary: "#8839ef",
        secondary: "#1e66f5",
        tertiary: "#ea76cb",
    },
    CuratedPalette {
        id: "nord",
        name: "Nord",
        is_light: false,
        bg: "#2e3440",
        surface: "#3b4252",
        text: "#eceff4",
        primary: "#88c0d0",
        secondary: "#81a1c1",
        tertiary: "#a3be8c",
    },
    CuratedPalette {
        id: "rose-pine",
        name: "Rose Pine",
        is_light: false,
        bg: "#191724",
        surface: "#26233a",
        text: "#e0def4",
        primary: "#ebbcba",
        secondary: "#c4a7e7",
        tertiary: "#9ccfd8",
    },
    CuratedPalette {
        id: "rose-pine-moon",
        name: "Rose Pine Moon",
        is_light: false,
        bg: "#232136",
        surface: "#2a273f",
        text: "#e0def4",
        primary: "#ea9a97",
        secondary: "#c4a7e7",
        tertiary: "#9ccfd8",
    },
    CuratedPalette {
        id: "rose-pine-dawn",
        name: "Rose Pine Dawn",
        is_light: true,
        bg: "#faf4ed",
        surface: "#f2e9e1",
        text: "#575279",
        primary: "#d7827e",
        secondary: "#907aa9",
        tertiary: "#56949f",
    },
    CuratedPalette {
        id: "tokyo-night",
        name: "Tokyo Night",
        is_light: false,
        bg: "#1a1b26",
        surface: "#24283b",
        text: "#c0caf5",
        primary: "#7aa2f7",
        secondary: "#bb9af7",
        tertiary: "#7dcfff",
    },
    CuratedPalette {
        id: "tokyo-night-storm",
        name: "Tokyo Night Storm",
        is_light: false,
        bg: "#24283b",
        surface: "#2f354e",
        text: "#c0caf5",
        primary: "#7aa2f7",
        secondary: "#9ece6a",
        tertiary: "#bb9af7",
    },
    CuratedPalette {
        id: "gruvbox-dark",
        name: "Gruvbox Dark",
        is_light: false,
        bg: "#282828",
        surface: "#3c3836",
        text: "#ebdbb2",
        primary: "#fe8019",
        secondary: "#fabd2f",
        tertiary: "#b8bb26",
    },
    CuratedPalette {
        id: "gruvbox-light",
        name: "Gruvbox Light",
        is_light: true,
        bg: "#fbf1c7",
        surface: "#ebdbb2",
        text: "#3c3836",
        primary: "#d65d0e",
        secondary: "#b57614",
        tertiary: "#79740e",
    },
    CuratedPalette {
        id: "kanagawa",
        name: "Kanagawa",
        is_light: false,
        bg: "#1f1f28",
        surface: "#2a2a37",
        text: "#dcd7ba",
        primary: "#7e9cd8",
        secondary: "#957fb8",
        tertiary: "#e6c384",
    },
    CuratedPalette {
        id: "everforest",
        name: "Everforest",
        is_light: false,
        bg: "#2d353b",
        surface: "#374145",
        text: "#d3c6aa",
        primary: "#a7c080",
        secondary: "#83c092",
        tertiary: "#dbbc7f",
    },
    CuratedPalette {
        id: "dracula",
        name: "Dracula",
        is_light: false,
        bg: "#282a36",
        surface: "#343746",
        text: "#f8f8f2",
        primary: "#bd93f9",
        secondary: "#ff79c6",
        tertiary: "#8be9fd",
    },
    CuratedPalette {
        id: "one-dark",
        name: "One Dark",
        is_light: false,
        bg: "#21252b",
        surface: "#2c313c",
        text: "#abb2bf",
        primary: "#61afef",
        secondary: "#c678dd",
        tertiary: "#98c379",
    },
    CuratedPalette {
        id: "solarized-dark",
        name: "Solarized Dark",
        is_light: false,
        bg: "#002b36",
        surface: "#073642",
        text: "#eee8d5",
        primary: "#268bd2",
        secondary: "#2aa198",
        tertiary: "#b58900",
    },
    CuratedPalette {
        id: "solarized-light",
        name: "Solarized Light",
        is_light: true,
        bg: "#fdf6e3",
        surface: "#eee8d5",
        text: "#586e75",
        primary: "#268bd2",
        secondary: "#2aa198",
        tertiary: "#cb4b16",
    },
    CuratedPalette {
        id: "monochrome-ink",
        name: "Monochrome Ink",
        is_light: false,
        bg: "#101114",
        surface: "#1a1c21",
        text: "#f0f2f5",
        primary: "#d8dce6",
        secondary: "#9aa2b1",
        tertiary: "#b6becb",
    },
    CuratedPalette {
        id: "crimson-obsidian",
        name: "Crimson Obsidian",
        is_light: false,
        bg: "#140d10",
        surface: "#21161b",
        text: "#f6ecee",
        primary: "#e05a6d",
        secondary: "#f0907a",
        tertiary: "#c7789a",
    },
    CuratedPalette {
        id: "emerald-glass",
        name: "Emerald Glass",
        is_light: false,
        bg: "#0c1614",
        surface: "#152420",
        text: "#e8f5f1",
        primary: "#43c59e",
        secondary: "#7ad6b4",
        tertiary: "#58a8c9",
    },
    CuratedPalette {
        id: "amber-dusk",
        name: "Amber Dusk",
        is_light: false,
        bg: "#17120e",
        surface: "#241d17",
        text: "#f5ede4",
        primary: "#e89c4f",
        secondary: "#d97354",
        tertiary: "#c9b372",
    },
    CuratedPalette {
        id: "cobalt-mist",
        name: "Cobalt Mist",
        is_light: false,
        bg: "#0f141e",
        surface: "#182130",
        text: "#ebf0fa",
        primary: "#5b9bf8",
        secondary: "#86b5fb",
        tertiary: "#62c5d8",
    },
    CuratedPalette {
        id: "graphite-slate",
        name: "Graphite Slate",
        is_light: false,
        bg: "#16181c",
        surface: "#22252b",
        text: "#e6e9ef",
        primary: "#8fa3bf",
        secondary: "#7690b2",
        tertiary: "#9ab5b0",
    },
    CuratedPalette {
        id: "violet-quartz",
        name: "Violet Quartz",
        is_light: false,
        bg: "#15111c",
        surface: "#211b2c",
        text: "#f1ecf8",
        primary: "#a77ef2",
        secondary: "#d284c8",
        tertiary: "#7e9cf2",
    },
    CuratedPalette {
        id: "terracotta-sand",
        name: "Terracotta Sand",
        is_light: true,
        bg: "#f7f1ea",
        surface: "#ede3d8",
        text: "#3a2e28",
        primary: "#c45e41",
        secondary: "#a67146",
        tertiary: "#5f8575",
    },
];

#[derive(Debug, Clone)]
pub struct ExtractedWallpaperColors {
    pub dominant_hue: f64,
    pub dominant_chroma: f64,
    pub secondary_hue: f64,
    pub avg_luminance: f64,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
}

/// Extracts dominant chromatic tones from an image using OKLCH chroma weighting
/// so near-black, near-white, and neutral background pixels never wash out vivid hues.
pub fn extract_wallpaper_colors(path: &Path) -> Result<ExtractedWallpaperColors, String> {
    let img = image::open(path)
        .map_err(|e| format!("failed to open wallpaper {}: {e}", path.display()))?;
    let thumb = img.thumbnail(144, 144);
    let (w, h) = thumb.dimensions();

    let mut hue_weights = [0.0f64; 36];
    let mut hue_chroma_sum = [0.0f64; 36];
    let mut hue_count = [0u32; 36];
    let mut lum_sum = 0.0f64;
    let mut total_pixels = 0u32;

    for y in 0..h {
        for x in 0..w {
            let p = thumb.get_pixel(x, y);
            let rgb = Rgb::new(p[0], p[1], p[2]);
            let ok = rgb_to_oklch(rgb);
            lum_sum += ok.l;
            total_pixels += 1;

            if ok.l < 0.14 || ok.l > 0.92 || ok.c < 0.045 {
                continue;
            }
            let bin = ((ok.h / 10.0).floor() as usize) % 36;
            // Weight strongly by squared chroma and balanced lightness so vivid subjects dominate.
            let mid_l_weight = 1.0 - ((ok.l - 0.56).abs() * 1.1).min(0.65);
            let weight = (ok.c * ok.c) * mid_l_weight * 100.0;
            hue_weights[bin] += weight;
            hue_chroma_sum[bin] += ok.c;
            hue_count[bin] += 1;
        }
    }

    let avg_luminance = if total_pixels > 0 {
        lum_sum / f64::from(total_pixels)
    } else {
        0.3
    };

    // Smooth circular 3-bin window to avoid bucket boundary jitter.
    let mut best_bin = 0usize;
    let mut best_score = 0.0f64;
    for i in 0..36 {
        let prev = (i + 35) % 36;
        let next = (i + 1) % 36;
        let score = hue_weights[prev] * 0.45 + hue_weights[i] + hue_weights[next] * 0.45;
        if score > best_score {
            best_score = score;
            best_bin = i;
        }
    }

    let dominant_hue = if best_score > 0.01 {
        best_bin as f64 * 10.0 + 5.0
    } else {
        220.0
    };
    let dominant_chroma = if hue_count[best_bin] > 0 {
        (hue_chroma_sum[best_bin] / f64::from(hue_count[best_bin])).clamp(0.08, 0.24)
    } else {
        0.04
    };

    // Find a harmonic secondary hue at least 35 degrees away if present, otherwise analogous +34 deg.
    let mut sec_bin = (best_bin + 4) % 36;
    let mut sec_score = 0.0f64;
    for (i, &w_val) in hue_weights.iter().enumerate() {
        let dist = ((i as isize - best_bin as isize).abs()).min(36 - (i as isize - best_bin as isize).abs());
        if dist >= 4 && w_val > sec_score {
            sec_score = w_val;
            sec_bin = i;
        }
    }
    let secondary_hue = if sec_score > best_score * 0.12 {
        sec_bin as f64 * 10.0 + 5.0
    } else {
        (dominant_hue + 32.0) % 360.0
    };
    let tertiary_hue = (dominant_hue + 330.0) % 360.0;

    let primary = oklch_to_rgb(Oklch {
        l: 0.70,
        c: dominant_chroma.clamp(0.14, 0.21),
        h: dominant_hue,
    });
    let secondary = oklch_to_rgb(Oklch {
        l: 0.74,
        c: (dominant_chroma * 0.85).clamp(0.09, 0.17),
        h: secondary_hue,
    });
    let tertiary = oklch_to_rgb(Oklch {
        l: 0.72,
        c: (dominant_chroma * 0.75).clamp(0.08, 0.15),
        h: tertiary_hue,
    });

    Ok(ExtractedWallpaperColors {
        dominant_hue,
        dominant_chroma,
        secondary_hue,
        avg_luminance,
        primary,
        secondary,
        tertiary,
    })
}

pub fn build_palette_from_seed(
    name: String,
    wallpaper_path: String,
    mode: &str,
    scheme: &str,
    extracted: &ExtractedWallpaperColors,
) -> ResolvedPalette {
    let is_light = mode == "light";
    let (chroma_mul, surface_tint) = match scheme {
        "monochrome" => (0.05, 0.004),
        "neutral" => (0.45, 0.012),
        "expressive" => (1.18, 0.028),
        "vibrant" => (1.12, 0.024),
        "fidelity" | "content" => (1.0, 0.020),
        _ => (0.95, 0.018),
    };

    let primary_c = (extracted.dominant_chroma * chroma_mul).clamp(0.02, 0.21);
    let primary = oklch_to_rgb(Oklch {
        l: if is_light { 0.52 } else { 0.71 },
        c: primary_c,
        h: extracted.dominant_hue,
    });
    let secondary = oklch_to_rgb(Oklch {
        l: if is_light { 0.54 } else { 0.75 },
        c: (primary_c * 0.82).clamp(0.02, 0.17),
        h: extracted.secondary_hue,
    });
    let tertiary = oklch_to_rgb(Oklch {
        l: if is_light { 0.56 } else { 0.73 },
        c: (primary_c * 0.72).clamp(0.02, 0.15),
        h: (extracted.dominant_hue + 325.0) % 360.0,
    });

    let (bg, s_base, s_raised, s_overlay, s_inter, t_pri, t_sec, t_mut, border, on_pri) =
        if is_light {
            (
                oklch_to_rgb(Oklch { l: 0.965, c: surface_tint, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.945, c: surface_tint * 1.1, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.915, c: surface_tint * 1.25, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.975, c: surface_tint, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.875, c: surface_tint * 1.4, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.19, c: 0.014, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.36, c: 0.012, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.52, c: 0.010, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.76, c: surface_tint * 1.5, h: extracted.dominant_hue }),
                Rgb::new(250, 250, 252),
            )
        } else {
            (
                oklch_to_rgb(Oklch { l: 0.145, c: surface_tint, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.175, c: surface_tint * 1.15, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.215, c: surface_tint * 1.25, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.245, c: surface_tint * 1.30, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.285, c: surface_tint * 1.45, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.94, c: 0.012, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.77, c: 0.012, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.60, c: 0.010, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.42, c: surface_tint * 2.0, h: extracted.dominant_hue }),
                oklch_to_rgb(Oklch { l: 0.15, c: 0.02, h: extracted.dominant_hue }),
            )
        };

    ResolvedPalette {
        name,
        mode: mode.to_string(),
        wallpaper_path,
        wallpaper_luminance: extracted.avg_luminance,
        bg,
        surface_base: s_base,
        surface_raised: s_raised,
        surface_overlay: s_overlay,
        surface_interactive: s_inter,
        text_primary: t_pri,
        text_secondary: t_sec,
        text_muted: t_mut,
        primary,
        on_primary: on_pri,
        secondary,
        tertiary,
        border,
        success: Rgb::new(82, 209, 138),
        warning: Rgb::new(240, 180, 76),
        error: Rgb::new(238, 92, 108),
    }
}

pub fn build_palette_from_curated(preset_id: &str, wallpaper_path: &str) -> ResolvedPalette {
    let p = CURATED_PALETTES
        .iter()
        .find(|item| item.id == preset_id)
        .unwrap_or(&CURATED_PALETTES[19]);
    let bg = Rgb::from_hex(p.bg).unwrap_or(Rgb::new(20, 16, 22));
    let surface = Rgb::from_hex(p.surface).unwrap_or(Rgb::new(32, 26, 36));
    let text = Rgb::from_hex(p.text).unwrap_or(Rgb::new(240, 238, 245));
    let primary = Rgb::from_hex(p.primary).unwrap_or(Rgb::new(224, 90, 109));
    let secondary = Rgb::from_hex(p.secondary).unwrap_or(Rgb::new(240, 144, 122));
    let tertiary = Rgb::from_hex(p.tertiary).unwrap_or(Rgb::new(199, 120, 154));

    let shift = if p.is_light {
        Rgb::new(0, 0, 0)
    } else {
        Rgb::new(255, 255, 255)
    };
    let on_pri = if rgb_to_oklch(primary).l > 0.62 {
        Rgb::new(18, 18, 22)
    } else {
        Rgb::new(250, 250, 252)
    };

    ResolvedPalette {
        name: p.name.to_string(),
        mode: if p.is_light { "light" } else { "dark" }.to_string(),
        wallpaper_path: wallpaper_path.to_string(),
        wallpaper_luminance: if p.is_light { 0.85 } else { 0.22 },
        bg,
        surface_base: surface,
        surface_raised: surface.mix(shift, 0.08),
        surface_overlay: surface.mix(shift, 0.14),
        surface_interactive: surface.mix(shift, 0.20),
        text_primary: text,
        text_secondary: text.mix(bg, 0.24),
        text_muted: text.mix(bg, 0.48),
        primary,
        on_primary: on_pri,
        secondary,
        tertiary,
        border: surface.mix(shift, 0.28),
        success: Rgb::new(82, 209, 138),
        warning: Rgb::new(240, 180, 76),
        error: Rgb::new(238, 92, 108),
    }
}

pub fn resolve_palette(cfg: &AetherConfig, active_wallpaper: Option<&Path>) -> ResolvedPalette {
    let wp_str = active_wallpaper
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| cfg.wallpaper.current.clone());

    match cfg.palette.source.as_str() {
        "custom" => {
            let primary =
                Rgb::from_hex(&cfg.palette.custom_primary).unwrap_or(Rgb::new(217, 91, 102));
            let secondary =
                Rgb::from_hex(&cfg.palette.custom_secondary).unwrap_or(Rgb::new(226, 139, 121));
            let tertiary =
                Rgb::from_hex(&cfg.palette.custom_accent).unwrap_or(Rgb::new(240, 160, 112));
            let ok = rgb_to_oklch(primary);
            let ok2 = rgb_to_oklch(secondary);
            let extracted = ExtractedWallpaperColors {
                dominant_hue: ok.h,
                dominant_chroma: ok.c.max(0.12),
                secondary_hue: ok2.h,
                avg_luminance: if cfg.theme.mode == "light" { 0.82 } else { 0.22 },
                primary,
                secondary,
                tertiary,
            };
            let mut pal = build_palette_from_seed(
                "Custom".to_string(),
                wp_str,
                &cfg.theme.mode,
                &cfg.palette.matugen_scheme,
                &extracted,
            );
            pal.primary = primary;
            pal.secondary = secondary;
            pal.tertiary = tertiary;
            if let Some(surf) = Rgb::from_hex(&cfg.palette.custom_surface) {
                pal.bg = surf;
                pal.surface_base = surf.mix(Rgb::new(255, 255, 255), 0.05);
                pal.surface_raised = surf.mix(Rgb::new(255, 255, 255), 0.11);
                pal.surface_overlay = surf.mix(Rgb::new(255, 255, 255), 0.16);
                pal.surface_interactive = surf.mix(Rgb::new(255, 255, 255), 0.22);
            }
            pal
        }
        "preset" => build_palette_from_curated(&cfg.palette.preset, &wp_str),
        _ => {
            if let Some(wp) = active_wallpaper
                && wp.is_file()
                && let Ok(extracted) = extract_wallpaper_colors(wp)
            {
                return build_palette_from_seed(
                    "Adaptive Wallpaper".to_string(),
                    wp_str,
                    &cfg.theme.mode,
                    &cfg.palette.matugen_scheme,
                    &extracted,
                );
            }
            build_palette_from_curated(&cfg.palette.preset, &wp_str)
        }
    }
}

pub fn sync_system_themes(cfg: &AetherConfig, palette: &ResolvedPalette) {
    if !cfg.palette.sync_system_apps {
        return;
    }

    let state_dir = aether_state_dir();
    let _ = fs::create_dir_all(&state_dir);
    if let Ok(json) = serde_json::to_string_pretty(palette) {
        let _ = fs::write(state_dir.join("palette.json"), json);
    }

    // Invoke matugen in adaptive wallpaper mode so user matugen templates also refresh cleanly.
    if cfg.palette.source == "wallpaper"
        && !palette.wallpaper_path.is_empty()
        && Path::new(&palette.wallpaper_path).is_file()
    {
        let scheme_flag = format!("scheme-{}", cfg.palette.matugen_scheme);
        let _ = Command::new("matugen")
            .args([
                "image",
                "--source-color-index",
                "0",
                "-t",
                &scheme_flag,
                "-m",
                &palette.mode,
                &palette.wallpaper_path,
            ])
            .output();
    }

    let conf = config_root();

    // Sync Hyprland colors (both Lua and .conf) so active/inactive borders match immediately.
    let hypr_lua = conf.join("hypr/lua.d/colors.lua");
    let lua_body = format!(
        "hl.config({{\n  general = {{\n    col = {{\n      active_border = {{ colors = {{ \"{}\", \"{}\" }}, angle = {} }},\n      inactive_border = \"{}\",\n    }},\n  }},\n}})\n",
        palette.primary.to_hypr_rgba(0xee),
        palette.secondary.to_hypr_rgba(0xdd),
        cfg.hyprland.border_gradient_angle,
        palette.border.to_hypr_rgba(0x66),
    );
    if let Some(parent) = hypr_lua.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&hypr_lua, lua_body);

    let hypr_conf = conf.join("hypr/conf.d/colors.conf");
    let conf_body = format!(
        "$aether_primary = {}\n$aether_secondary = {}\n$aether_inactive = {}\ngeneral {{\n  col.active_border = {} {} {}deg\n  col.inactive_border = {}\n}}\n",
        palette.primary.to_hypr_rgba(0xee),
        palette.secondary.to_hypr_rgba(0xdd),
        palette.border.to_hypr_rgba(0x66),
        palette.primary.to_hypr_rgba(0xee),
        palette.secondary.to_hypr_rgba(0xdd),
        cfg.hyprland.border_gradient_angle,
        palette.border.to_hypr_rgba(0x66),
    );
    if let Some(parent) = hypr_conf.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&hypr_conf, conf_body);

    // Live apply border colors to running Hyprland without a full reload flash.
    crate::hyprland::apply_border_colors(
        &palette.primary.to_hypr_rgba(0xee),
        &palette.secondary.to_hypr_rgba(0xdd),
        &palette.border.to_hypr_rgba(0x66),
        cfg.hyprland.border_gradient_angle,
    );

    if cfg.terminal.sync_palette {
        write_terminal_themes(&conf, palette);
    }
    write_gtk_qt_themes(&conf, palette);
}

fn write_terminal_themes(conf: &Path, p: &ResolvedPalette) {
    let kitty_theme = format!(
        "foreground {}\nbackground {}\ncursor {}\ncursor_text_color {}\nselection_foreground {}\nselection_background {}\ncolor0 {}\ncolor8 {}\ncolor1 {}\ncolor9 {}\ncolor2 {}\ncolor10 {}\ncolor3 {}\ncolor11 {}\ncolor4 {}\ncolor12 {}\ncolor5 {}\ncolor13 {}\ncolor6 {}\ncolor14 {}\ncolor7 {}\ncolor15 {}\n",
        p.text_primary.to_hex(),
        p.bg.to_hex(),
        p.primary.to_hex(),
        p.on_primary.to_hex(),
        p.on_primary.to_hex(),
        p.primary.to_hex(),
        p.surface_base.to_hex(),
        p.surface_interactive.to_hex(),
        p.error.to_hex(),
        p.error.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.success.to_hex(),
        p.success.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.warning.to_hex(),
        p.warning.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.primary.to_hex(),
        p.primary.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.secondary.to_hex(),
        p.secondary.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.tertiary.to_hex(),
        p.tertiary.mix(Rgb::new(255, 255, 255), 0.18).to_hex(),
        p.text_secondary.to_hex(),
        p.text_primary.to_hex(),
    );
    let kitty_dir = conf.join("kitty");
    let _ = fs::create_dir_all(&kitty_dir);
    let _ = fs::write(kitty_dir.join("colors.conf"), kitty_theme);

    let ghostty_dir = conf.join("ghostty");
    let _ = fs::create_dir_all(&ghostty_dir);
    let ghostty_theme = format!(
        "background = {}\nforeground = {}\ncursor-color = {}\nselection-background = {}\nselection-foreground = {}\npalette = 0={}\npalette = 1={}\npalette = 2={}\npalette = 3={}\npalette = 4={}\npalette = 5={}\npalette = 6={}\npalette = 7={}\n",
        p.bg.to_hex(),
        p.text_primary.to_hex(),
        p.primary.to_hex(),
        p.primary.to_hex(),
        p.on_primary.to_hex(),
        p.surface_base.to_hex(),
        p.error.to_hex(),
        p.success.to_hex(),
        p.warning.to_hex(),
        p.primary.to_hex(),
        p.secondary.to_hex(),
        p.tertiary.to_hex(),
        p.text_primary.to_hex(),
    );
    let _ = fs::write(ghostty_dir.join("colors.conf"), ghostty_theme);

    let fish_dir = conf.join("fish/conf.d");
    let _ = fs::create_dir_all(&fish_dir);
    let fish_theme = format!(
        "set -g fish_color_normal {}\nset -g fish_color_command {}\nset -g fish_color_param {}\nset -g fish_color_quote {}\nset -g fish_color_error {}\nset -g fish_color_comment {}\nset -g fish_color_autosuggestion {}\n",
        p.text_primary.to_bare_hex(),
        p.primary.to_bare_hex(),
        p.secondary.to_bare_hex(),
        p.tertiary.to_bare_hex(),
        p.error.to_bare_hex(),
        p.text_muted.to_bare_hex(),
        p.text_muted.to_bare_hex(),
    );
    let _ = fs::write(fish_dir.join("aether_theme.fish"), fish_theme);

    let btop_dir = conf.join("btop/themes");
    let _ = fs::create_dir_all(&btop_dir);
    let btop_theme = format!(
        "theme[main_bg]=\"{}\"\ntheme[main_fg]=\"{}\"\ntheme[title]=\"{}\"\ntheme[hi_fg]=\"{}\"\ntheme[selected_bg]=\"{}\"\ntheme[selected_fg]=\"{}\"\ntheme[inactive_fg]=\"{}\"\ntheme[proc_misc]=\"{}\"\ntheme[cpu_box]=\"{}\"\ntheme[mem_box]=\"{}\"\ntheme[net_box]=\"{}\"\ntheme[proc_box]=\"{}\"\ntheme[div_line]=\"{}\"\ntheme[temp_start]=\"{}\"\ntheme[temp_mid]=\"{}\"\ntheme[temp_end]=\"{}\"\ntheme[cpu_start]=\"{}\"\ntheme[cpu_mid]=\"{}\"\ntheme[cpu_end]=\"{}\"\n",
        p.bg.to_hex(),
        p.text_primary.to_hex(),
        p.primary.to_hex(),
        p.secondary.to_hex(),
        p.primary.to_hex(),
        p.on_primary.to_hex(),
        p.text_muted.to_hex(),
        p.tertiary.to_hex(),
        p.border.to_hex(),
        p.border.to_hex(),
        p.border.to_hex(),
        p.border.to_hex(),
        p.border.to_hex(),
        p.success.to_hex(),
        p.warning.to_hex(),
        p.error.to_hex(),
        p.primary.to_hex(),
        p.secondary.to_hex(),
        p.error.to_hex(),
    );
    let _ = fs::write(btop_dir.join("aether.theme"), btop_theme);
}

fn write_gtk_qt_themes(conf: &Path, p: &ResolvedPalette) {
    let gtk_css = format!(
        "@define-color accent_color {};\n@define-color accent_bg_color {};\n@define-color accent_fg_color {};\n@define-color window_bg_color {};\n@define-color window_fg_color {};\n@define-color view_bg_color {};\n@define-color view_fg_color {};\n@define-color headerbar_bg_color {};\n@define-color headerbar_fg_color {};\n@define-color card_bg_color {};\n@define-color card_fg_color {};\n",
        p.primary.to_hex(),
        p.primary.to_hex(),
        p.on_primary.to_hex(),
        p.bg.to_hex(),
        p.text_primary.to_hex(),
        p.surface_base.to_hex(),
        p.text_primary.to_hex(),
        p.surface_base.to_hex(),
        p.text_primary.to_hex(),
        p.surface_raised.to_hex(),
        p.text_primary.to_hex(),
    );
    for dir_name in ["gtk-3.0", "gtk-4.0"] {
        let dir = conf.join(dir_name);
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("colors.css"), &gtk_css);
    }

    let qt_scheme = format!(
        "[ColorScheme]\nactive_colors=#ff{fg}, #ff{sr}, #ff{si}, #ff{bd}, #ff{sb}, #ff{bd}, #ff{fg}, #ff{fg}, #ff{fg}, #ff{bg}, #ff{bg}, #ff{sb}, #ff{pr}, #ff{op}, #ff{pr}, #ff{sc}, #ff{sr}, #ff{fg}, #ff{sb}, #ff{fg}, #80{fg}\ninactive_colors=#ff{fs}, #ff{sr}, #ff{si}, #ff{bd}, #ff{sb}, #ff{bd}, #ff{fs}, #ff{fg}, #ff{fs}, #ff{bg}, #ff{bg}, #ff{sb}, #ff{pr}, #ff{op}, #ff{pr}, #ff{sc}, #ff{sr}, #ff{fg}, #ff{sb}, #ff{fg}, #80{fs}\ndisabled_colors=#ff{fm}, #ff{sb}, #ff{sr}, #ff{bd}, #ff{sb}, #ff{bd}, #ff{fm}, #ff{fg}, #ff{fm}, #ff{bg}, #ff{bg}, #ff{sb}, #ff{sr}, #ff{fm}, #ff{pr}, #ff{sc}, #ff{sb}, #ff{fg}, #ff{sb}, #ff{fg}, #80{fm}\n",
        fg = p.text_primary.to_bare_hex(),
        fs = p.text_secondary.to_bare_hex(),
        fm = p.text_muted.to_bare_hex(),
        bg = p.bg.to_bare_hex(),
        sb = p.surface_base.to_bare_hex(),
        sr = p.surface_raised.to_bare_hex(),
        si = p.surface_interactive.to_bare_hex(),
        bd = p.border.to_bare_hex(),
        pr = p.primary.to_bare_hex(),
        op = p.on_primary.to_bare_hex(),
        sc = p.secondary.to_bare_hex(),
    );
    for qt in ["qt5ct", "qt6ct"] {
        let dir = conf.join(qt).join("colors");
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("aether.conf"), &qt_scheme);
    }
}
