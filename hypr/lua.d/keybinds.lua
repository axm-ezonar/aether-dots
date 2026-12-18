local mod = "SUPER"
local term = "kitty"

hl.bind(mod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true, description = "Move window" })
hl.bind(mod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true, description = "Resize window" })

hl.bind(mod .. " + RETURN",    hl.dsp.exec_cmd(term), { description = "Open terminal" })
hl.bind(mod .. " + Q",         hl.dsp.window.close(), { description = "Close active window" })
hl.bind(mod .. " + SHIFT + F", hl.dsp.window.float({ action = "toggle" }), { description = "Toggle floating window" })
hl.bind(mod .. " + ALT + F",   hl.dsp.window.fullscreen({ mode = "maximized", action = "toggle" }), { description = "Toggle maximized window" })

hl.bind(mod .. " + Left",  hl.dsp.focus({ direction = "left" }),  { description = "Focus left" })
hl.bind(mod .. " + Right", hl.dsp.focus({ direction = "right" }), { description = "Focus right" })
hl.bind(mod .. " + Up",    hl.dsp.focus({ direction = "up" }),    { description = "Focus up" })
hl.bind(mod .. " + Down",  hl.dsp.focus({ direction = "down" }),  { description = "Focus down" })

hl.bind(mod .. " + CTRL + Left",  hl.dsp.window.move({ direction = "l" }), { description = "Move window left" })
hl.bind(mod .. " + CTRL + Right", hl.dsp.window.move({ direction = "r" }), { description = "Move window right" })
hl.bind(mod .. " + CTRL + Up",    hl.dsp.window.move({ direction = "u" }), { description = "Move window up" })
hl.bind(mod .. " + CTRL + Down",  hl.dsp.window.move({ direction = "d" }), { description = "Move window down" })

hl.bind(mod .. " + SHIFT + Left",  hl.dsp.window.resize({ x = -48, y = 0, relative = true }), { repeating = true, description = "Resize narrower" })
hl.bind(mod .. " + SHIFT + Right", hl.dsp.window.resize({ x = 48, y = 0, relative = true }),  { repeating = true, description = "Resize wider" })
hl.bind(mod .. " + SHIFT + Up",    hl.dsp.window.resize({ x = 0, y = -48, relative = true }), { repeating = true, description = "Resize shorter" })
hl.bind(mod .. " + SHIFT + Down",  hl.dsp.window.resize({ x = 0, y = 48, relative = true }),  { repeating = true, description = "Resize taller" })

hl.bind(mod .. " + SPACE",   hl.dsp.exec_cmd("aether ipc launcher toggle"),       { description = "Toggle spotlight launcher" })
hl.bind(mod .. " + TAB",     hl.dsp.exec_cmd("aether ipc overview toggle"),       { description = "Toggle workspace overview" })
hl.bind(mod .. " + D",       hl.dsp.exec_cmd("aether ipc dashboard toggle"),      { description = "Toggle dashboard" })
hl.bind(mod .. " + C",       hl.dsp.exec_cmd("aether ipc control-center toggle"), { description = "Toggle control center" })
hl.bind(mod .. " + V",       hl.dsp.exec_cmd("aether ipc clipboard toggle"),      { description = "Toggle clipboard history" })
hl.bind(mod .. " + W",       hl.dsp.exec_cmd("aether ipc wallpaper open"),        { description = "Open wallpaper studio" })
hl.bind(mod .. " + SLASH",   hl.dsp.exec_cmd("aether ipc keybinds toggle"),       { description = "Toggle keybind sheet" })
hl.bind(mod .. " + COMMA",   hl.dsp.exec_cmd("aether ipc settings toggle"),       { description = "Open settings studio" })
hl.bind(mod .. " + N",       hl.dsp.exec_cmd("aether ipc notifications toggle"),  { description = "Toggle notification drawer" })
hl.bind(mod .. " + P",       hl.dsp.exec_cmd("aether ipc procmon toggle"),        { description = "Toggle process monitor" })
hl.bind(mod .. " + S",       hl.dsp.exec_cmd("aether scratchpad"),                { description = "Toggle scratchpad drawer" })
hl.bind(mod .. " + SHIFT + O", hl.dsp.exec_cmd("aether ocr"),                     { description = "Capture screen text via OCR" })
hl.bind(mod .. " + SHIFT + C", hl.dsp.exec_cmd("aether colorpicker"),             { description = "Pick screen color swatch" })
hl.bind(mod .. " + ALT + G", hl.dsp.exec_cmd("aether ipc gamemode toggle"),       { description = "Toggle game mode" })
hl.bind(mod .. " + ALT + M", hl.dsp.exec_cmd("aether ipc focus toggle"),          { description = "Toggle focus mode" })
hl.bind(mod .. " + L",       hl.dsp.exec_cmd("aether ipc lock"),                  { locked = true, description = "Lock session" })
hl.bind(mod .. " + R",       hl.dsp.exec_cmd("aether reload"),                    { description = "Reload Aether shell" })

hl.bind("Print",                   hl.dsp.exec_cmd("aether ipc screenshot region"),        { locked = true, description = "Region screenshot" })
hl.bind("SHIFT + Print",           hl.dsp.exec_cmd("aether ipc screenshot region --edit"), { locked = true, description = "Region screenshot and annotate" })
hl.bind(mod .. " + Print",         hl.dsp.exec_cmd("aether ipc screenshot full"),          { locked = true, description = "Full-screen screenshot" })
hl.bind(mod .. " + SHIFT + Print", hl.dsp.exec_cmd("aether ipc screenshot full --edit"),   { locked = true, description = "Full-screen screenshot and annotate" })
hl.bind(mod .. " + SHIFT + R",     hl.dsp.exec_cmd("aether ipc record toggle"),            { description = "Toggle screen recording" })

hl.bind(mod .. " + SHIFT + mouse_down", hl.dsp.exec_cmd("aether zoom in"),    { description = "Display zoom in" })
hl.bind(mod .. " + SHIFT + mouse_up",   hl.dsp.exec_cmd("aether zoom out"),   { description = "Display zoom out" })
hl.bind(mod .. " + SHIFT + Z",          hl.dsp.exec_cmd("aether zoom reset"), { description = "Reset display zoom" })

hl.bind("XF86AudioRaiseVolume",  hl.dsp.exec_cmd("aether volume raise"),     { repeating = true, locked = true, description = "Volume up" })
hl.bind("XF86AudioLowerVolume",  hl.dsp.exec_cmd("aether volume lower"),     { repeating = true, locked = true, description = "Volume down" })
hl.bind("XF86AudioMute",         hl.dsp.exec_cmd("aether volume mute"),      { locked = true, description = "Toggle output mute" })
hl.bind("XF86AudioMicMute",      hl.dsp.exec_cmd("aether volume mic-mute"),  { locked = true, description = "Toggle microphone mute" })
hl.bind("XF86MonBrightnessUp",   hl.dsp.exec_cmd("aether brightness raise"), { repeating = true, locked = true, description = "Brightness up" })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("aether brightness lower"), { repeating = true, locked = true, description = "Brightness down" })
hl.bind("XF86AudioPlay",         hl.dsp.exec_cmd("playerctl play-pause"),    { locked = true, description = "Play or pause media" })
hl.bind("XF86AudioPause",        hl.dsp.exec_cmd("playerctl play-pause"),    { locked = true, description = "Pause media" })
hl.bind("XF86AudioNext",         hl.dsp.exec_cmd("playerctl next"),          { locked = true, description = "Next track" })
hl.bind("XF86AudioPrev",         hl.dsp.exec_cmd("playerctl previous"),      { locked = true, description = "Previous track" })

for i = 1, 10 do
  local ws = tostring(i)
  local key = tostring(i % 10)
  hl.bind(mod .. " + " .. key,         hl.dsp.focus({ workspace = ws }),       { description = "Switch to workspace " .. ws })
  hl.bind(mod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = ws }), { description = "Move window to workspace " .. ws })
end
