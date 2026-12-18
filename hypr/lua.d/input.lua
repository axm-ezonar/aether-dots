hl.config({
  input = {
    kb_layout = "us",
    kb_options = "grp:alt_shift_toggle",
    follow_mouse = 1,
    accel_profile = "flat",
    sensitivity = 0.0,
    touchpad = {
      natural_scroll = true,
      disable_while_typing = false,
    },
  },
  cursor = {
    zoom_factor = 1.0,
    zoom_rigid = false,
  },
})

hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })
