hl.layer_rule({
  name = "aether-glass",
  match = { namespace = "^aether-(bar|island|dock|dashboard|control|launcher|clipboard|osd|notifications|wallpaper-picker|settings|procmon|keybinds)$" },
  blur = true,
  ignore_alpha = 0.12,
})

hl.layer_rule({
  name = "aether-instant",
  match = { namespace = "^aether-(wallpaper|region|touch-edge)$" },
  no_anim = true,
})
