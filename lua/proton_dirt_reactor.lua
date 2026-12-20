-- THE HIGHLY QUESTIONABLE DIRT REACTOR
-- Run in Executor, then close the developer menu. Click the orbiting blocks!
-- All visuals are native Proton entities. Stop the script to clean everything up.
-- No external textures, sounds, packets or player/world edits are required.

local screen = Client.GetScreen()
local width = math.min(620, screen.width - 24)
local height = 400
local cx, cy = width / 2, 160
local charge, score, paused, busy = 0, 0, false, false
local generation = 0
local orbits, confetti = {}, {}
local TAU = math.pi * 2

-- Proton's native packing is BBGGRRAA, not conventional RRGGBBAA.
local function color(r, g, b, a)
    return b * 16777216 + g * 65536 + r * 256 + (a or 255)
end
local palette = {
    color(90, 235, 255), color(255, 210, 90),
    color(255, 120, 195), color(150, 255, 150)
}

Script.On("OnProtonResult", "reactor_errors", function(id, operation, success, message)
    if success == 0 then Log("Reactor: " .. id .. " / " .. operation .. ": " .. message) end
end)

Proton.Panel("reactor", {
    x=math.max(12, (screen.width-width)/2), y=math.max(12, (screen.height-height)/2),
    width=width, height=height, alpha=0, color=color(20, 42, 62, 235)
})
Proton.Text("heading", {parent="reactor", x=20, y=12,
    text="`wTHE HIGHLY QUESTIONABLE DIRT REACTOR", fontScale=0.7, alpha=0})
Proton.Text("hint", {parent="reactor", x=20, y=42,
    text="`oClick the orbiting blocks. Science is optional.", fontScale=0.52, alpha=0})
Proton.Text("status", {parent="reactor", x=20, y=height-139,
    text="`9Containment: probably fine", fontScale=0.57, alpha=0})
Proton.Text("score", {parent="reactor", x=20, y=height-112,
    text="`wDirt collected: 0", fontScale=0.55, alpha=0})
Proton.Progress("charge", {parent="reactor", x=20, y=height-82,
    width=width-40, height=20, value=0, alpha=0})
Proton.Button("overload", {parent="reactor", x=20, y=height-49,
    width=width/2-26, height=36, text="DO NOT PRESS", fontScale=0.57, alpha=0})
Proton.Button("pause", {parent="reactor", x=width/2+6, y=height-49,
    width=width/2-26, height=36, text="Freeze time", fontScale=0.57, alpha=0})

Proton.Item("core", {parent="reactor", x=cx-26, y=cy-26,
    itemID=2, frameType=-1, scaleX=1.7, scaleY=1.7, alpha=0})
Proton.Text("core_label", {parent="reactor", x=cx-43, y=cy+37,
    text="`w100% DIRT", fontScale=0.52, alpha=0})

-- A pool avoids continually creating/deleting entities during the show.
for i=1,16 do
    local id = "confetti_" .. i
    confetti[i] = id
    Proton.Text(id, {parent="reactor", x=cx, y=cy, text=i%4==0 and "DIRT" or "+",
        fontScale=0.65, color=palette[(i-1)%#palette+1], alpha=0})
end

for i=1,8 do
    local id = "orb_" .. i
    local angle = (i-1)*TAU/8
    orbits[id] = {angle=angle, radius=i%2==0 and 106 or 74, speed=i%2==0 and 1 or -1}
    local orb = orbits[id]
    Proton.Item(id, {parent="reactor", x=cx+math.cos(angle)*orb.radius-12,
        y=cy+math.sin(angle)*orb.radius*0.6-12, itemID=2,
        frameType=-1, scaleX=0.8, scaleY=0.8, clickable=true, alpha=0})
end

-- Only fade the visible HUD, leaving the hidden confetti pool untouched.
local visible = {"reactor", "heading", "hint", "status", "score", "charge",
    "overload", "pause", "core", "core_label"}
for id in pairs(orbits) do visible[#visible+1] = id end
for _, id in ipairs(visible) do
    Proton.Animate(id, {property="alpha", alpha=1, duration=550, ease="smooth"})
end
Proton.Animate("core", {property="scale", scaleX=2.1, scaleY=2.1,
    duration=950, loop="pingpong", ease="smooth"})

local function advance(id)
    if paused then return end
    local orb = orbits[id]
    orb.angle = orb.angle + orb.speed*TAU/24
    Proton.Animate(id, {property="position",
        x=cx+math.cos(orb.angle)*orb.radius-12,
        y=cy+math.sin(orb.angle)*orb.radius*0.6-12,
        duration=busy and 65 or 160, ease="linear"})
end

Script.On("OnProtonAnimation", "reactor_orbits", function(id, property)
    if property == "position" and orbits[id] then advance(id) end
end)
for id in pairs(orbits) do advance(id) end

local function updateCharge(amount)
    charge = math.min(100, charge+amount)
    Proton.Set("charge", {value=charge/100})
end

local function overload()
    if busy then return end
    busy = true
    generation = generation+1
    local thisShow = generation
    charge = 0
    Proton.Set("charge", {value=0})
    Proton.Set("status", {text="`4WARNING: THE DIRT HAS BECOME SELF-AWARE"})
    Proton.Set("core_label", {text="`wOH NO.", color=palette[2]})
    Proton.Set("overload", {enabled=false})

    -- Simultaneous native translation, rotation and fade animations.
    -- 16 pieces * 5 commands stays within the per-script pending queue limit.
    for i, id in ipairs(confetti) do
        local angle = (i-1)*TAU/#confetti
        local reach = 100+(i%4)*22
        Proton.StopAnimation(id)
        Proton.Set(id, {x=cx-12, y=cy-8, alpha=1, rotation=0})
        Proton.Animate(id, {property="position", x=cx+math.cos(angle)*reach,
            y=cy+math.sin(angle)*reach*0.55, duration=1250, ease="easeOut"})
        Proton.Animate(id, {property="rotation", rotation=i%2==0 and 300 or -300,
            duration=1250, ease="linear"})
        Proton.Animate(id, {property="alpha", alpha=0, delay=450, duration=800})
    end

    Proton.StopAnimation("core", "scale")
    Proton.Animate("core", {property="scale", scaleX=3.2, scaleY=3.2, duration=300})
    Proton.Animate("heading", {property="rotation", rotation=3, duration=100, loop="pingpong"})
    Script.After(350, function()
        if generation ~= thisShow then return end
        Proton.Animate("core", {property="scale", scaleX=1.7, scaleY=1.7, duration=650})
    end)
    Script.After(1700, function()
        if generation ~= thisShow then return end
        busy = false
        Proton.StopAnimation("heading", "rotation")
        Proton.Set("heading", {rotation=0})
        Proton.Set("status", {text="`2Crisis resolved. It only wanted a hug."})
        Proton.Set("core_label", {text="`wGOOD DIRT", color=color(255,255,255)})
        Proton.Set("overload", {enabled=true})
        Proton.Animate("core", {property="scale", scaleX=2.1, scaleY=2.1,
            duration=950, loop="pingpong"})
    end)
end

Script.On("OnProtonEvent", "reactor_controls", function(id, event)
    if event ~= "click" then return end
    if id == "overload" then
        overload()
    elseif id == "pause" then
        paused = not paused
        Proton.Set("pause", {text=paused and "Resume time" or "Freeze time"})
        for orbID in pairs(orbits) do
            if paused then Proton.StopAnimation(orbID, "position") else advance(orbID) end
        end
    elseif orbits[id] then
        score = score+1
        Proton.SetComponent("score", "TextRender", {text="`wDirt collected: " .. score})
        if not busy then
            updateCharge(13)
            if charge >= 100 then overload() end
        end
    end
end)

Script.Every(600, function()
    if not paused and not busy then
        updateCharge(3)
        if charge >= 100 then overload() end
    end
end)

Sleep(-1)
