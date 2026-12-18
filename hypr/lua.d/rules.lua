hl.layer_rule({
  name = "aether-glass",
  match = { namespace = "^aether-(bar|dock|launcher|overview|keybinds|osd|notifications)$" },
  blur = true,
  ignore_alpha = 0.14,
})

hl.layer_rule({
  name = "aether-instant",
  match = { namespace = "^aether-(widgets|wallpaper)$" },
  no_anim = true,
})

hl.window_rule({
  name = "aether-settings-float",
  match = { class = "^dev\\.aether\\.shell$" },
  float = true,
  size = { 1140, 740 },
  center = true,
})
