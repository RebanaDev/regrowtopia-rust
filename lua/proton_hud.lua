-- Native Proton components, game fonts, inventory icons and engine animations.
-- Stop the script in Executor to remove everything it owns.
Script.On("OnProtonResult", "native_errors", function(id, operation, success, message)
    if success == 0 then Log("Proton " .. operation .. " (" .. id .. "): " .. message) end
end)

Proton.Panel("hud", {x=60, y=120, width=320, height=210, alpha=0})
Proton.Text("title", {parent="hud", x=16, y=12, text="`wNative Lua HUD", fontScale=0.8, alpha=0})
Proton.Item("icon", {parent="hud", x=20, y=58, itemID=2, count=25, alpha=0})
Proton.Text("counter", {parent="hud", x=80, y=65, text="Clicks: 0", alpha=0})
Proton.Progress("meter", {parent="hud", x=16, y=110, width=288, height=22, value=0, alpha=0})
Proton.Button("increment", {parent="hud", x=16, y=150, width=185, height=42, text="Add progress", alpha=0})
Proton.Checkbox("pulse", {parent="hud", x=215, y=153, text="Pulse", checked=false, alpha=0})

-- Commands run in order on the game thread. The subtree exists before this fade.
Proton.Animate("hud", {property="alpha", alpha=1, duration=400, recursive=true})
local clicks = 0
Script.On("OnProtonEvent", "native_buttons", function(id, event, value)
    if id == "increment" and event == "click" then
        clicks = clicks + 1
        Proton.SetComponent("counter", "TextRender", {text="Clicks: " .. clicks})
        Proton.Set("meter", {value=(clicks % 11)/10})
        Proton.Animate("icon", {property="position", x=25, y=58, duration=160})
    elseif id == "pulse" and event == "change" then
        if value == 1 then
            Proton.Animate("icon", {property="scale", scaleX=1.3, scaleY=1.3,
                duration=600, ease="smooth", loop="pingpong"})
        else
            Proton.StopAnimation("icon", "scale")
            Proton.Set("icon", {scaleX=1, scaleY=1})
        end
    end
end)
Sleep(-1)
