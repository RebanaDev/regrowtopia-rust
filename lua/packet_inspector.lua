-- Observe outgoing text and incoming variants. Returning true blocks a packet.
UI.Window("packets", {title = "Packet inspector", width = 480, height = 180})
UI.Text("last", {parent = "packets", text = "Waiting for packets..."})
UI.Checkbox("inspect", {parent = "packets", text = "Inspect", value = true})

Script.On("OnSendPacket", "inspect_text", function(kind, text)
    local inspect = UI.Get("inspect")
    if inspect and inspect.value then
        UI.Set("last", {text = string.format("Outgoing type %d: %s", kind, text:sub(1, 1500))})
    end
    return false
end)

Script.On("OnVariant", "inspect_variants", function(v)
    if v[0] == "OnConsoleMessage" then Log(tostring(v[1])) end
    return false
end)

-- Remove just this script's handler with:
-- Script.Off("OnSendPacket", "inspect_text")
Sleep(-1)
