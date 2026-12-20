-- Run through Developer Menu > Executor. Stop the script to remove its UI and overlay.
UI.Window("tools", {title = "Lua client tools", width = 360, height = 280})
UI.Text("status", {parent = "tools", text = "Waiting for a world..."})
UI.Checkbox("overlay", {parent = "tools", text = "Mark players", value = true})
UI.Slider("music", {parent = "tools", text = "Music", min = 0, max = 1,
    value = Client.GetSettings().musicVolume})
UI.Button("celebrate", {parent = "tools", text = "Local hearts"})
UI.Button("dialog", {parent = "tools", text = "Custom native dialog"})

Script.On("OnUI", "tools", function(id, event, value)
    if id == "music" and event == "change" then
        Client.SetSetting("musicVolume", value)
    elseif id == "celebrate" and event == "click" then
        local me = GetLocal()
        if me.netid ~= -1 then Client.EmitParticle("heart", me.pos.x, me.pos.y) end
    elseif id == "dialog" and event == "click" then
        Client.ShowDialog("add_label|big|Local Lua dialog|left|\n" ..
            "add_text_input|message|Message:|Hello|64|\nend_dialog|lua_example||Done|")
    end
end)

Script.On("OnDialogResult", "result", function(text)
    Log("Local dialog: " .. text)
end)

Script.Every(100, function()
    local me = GetLocal()
    UI.Set("status", {text = me.netid == -1 and "Not in a world" or
        string.format("%s: %.0f, %.0f", me.name, me.pos.x, me.pos.y)})
    Render.Begin()
    local overlay = UI.Get("overlay")
    if overlay and overlay.value then
        for _, player in ipairs(Client.GetPlayers()) do
            Render.Circle({x = player.pos.x + 10, y = player.pos.y + 15,
                radius = 18, world = true, r = 100, g = 255, b = 180})
        end
    end
    Render.Present()
end)
Sleep(-1)
