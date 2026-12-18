hl.config({
  animations = {
    enabled = true,
  },
})

hl.curve("aetherOut",   { type = "bezier", points = { {0.16, 1.0}, {0.3, 1.0} } })
hl.curve("aetherMorph", { type = "bezier", points = { {0.4, 0.0},  {0.2, 1.0} } })
hl.curve("aetherQuick", { type = "bezier", points = { {0.12, 0.0}, {0.18, 1.0} } })

hl.animation({ leaf = "global",     enabled = true, speed = 6.0, bezier = "aetherOut" })
hl.animation({ leaf = "windows",    enabled = true, speed = 4.0, bezier = "aetherOut",   style = "popin 88%" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 2.5, bezier = "aetherQuick", style = "popin 90%" })
hl.animation({ leaf = "border",     enabled = true, speed = 4.0, bezier = "aetherOut" })
hl.animation({ leaf = "fade",       enabled = true, speed = 3.0, bezier = "aetherMorph" })
hl.animation({ leaf = "layers",     enabled = true, speed = 3.0, bezier = "aetherOut",   style = "fade" })
hl.animation({ leaf = "layersIn",   enabled = true, speed = 3.0, bezier = "aetherOut",   style = "fade" })
hl.animation({ leaf = "layersOut",  enabled = true, speed = 2.0, bezier = "aetherQuick", style = "fade" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 3.5, bezier = "aetherOut",   style = "slide" })
hl.animation({ leaf = "zoomFactor", enabled = true, speed = 4.5, bezier = "aetherQuick" })
