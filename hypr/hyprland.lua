local home = os.getenv("HOME") or ""
local base = (os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/hypr/lua.d/"

local modules = {
  "monitors.lua",
  "input.lua",
  "appearance.lua",
  "colors.lua",
  "animations.lua",
  "rules.lua",
  "shaders.lua",
  "keybinds.lua",
  "autostart.lua",
}

for _, file in ipairs(modules) do
  pcall(dofile, base .. file)
end
