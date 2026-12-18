hl.config({
  general = {
    border_size = 1,
    gaps_in = 4,
    gaps_out = 8,
    float_gaps = 8,
    resize_on_border = true,
    extend_border_grab_area = 24,
  },
  decoration = {
    rounding = 12,
    rounding_power = 2.0,
    active_opacity = 1.0,
    inactive_opacity = 0.98,
    blur = {
      enabled = true,
      size = 5,
      passes = 2,
      new_optimizations = true,
      xray = false,
      noise = 0.01,
      contrast = 0.95,
      brightness = 0.94,
      vibrancy = 0.12,
    },
    shadow = {
      enabled = true,
      range = 14,
      render_power = 3,
      color = "rgba(00000038)",
    },
  },
  misc = {
    disable_hyprland_logo = true,
    disable_splash_rendering = true,
    focus_on_activate = false,
  },
})
