
-- Built inside each script's sandbox, never shared between Lua states.
Script.On = AddHook
local timers, nextTimer, timerCount = {}, 0, 0
local timerHookInstalled = false
local function addTimer(ms, callback, repeating)
    assert(type(ms) == 'number' and ms == ms and ms >= 1 and ms <= 86400000, 'Timer interval must be 1..86400000 ms')
    assert(type(callback) == 'function', 'Timer callback must be a function')
    assert(timerCount < 256, 'Timer limit is 256 per script')
    nextTimer = nextTimer + 1
    timers[nextTimer] = {due = Script.GetTime() + ms, interval = repeating and ms or nil, callback = callback}
    timerCount = timerCount + 1
    if not timerHookInstalled then
        timerHookInstalled = true
        AddHook('OnUpdate', '__lua_timers', function()
            local now, due = Script.GetTime(), {}
            for id, timer in pairs(timers) do
                if timer.due <= now then due[#due + 1] = id end
            end
            table.sort(due)
            for _, id in ipairs(due) do
                local timer = timers[id]
                if timer then
                    if timer.interval then timer.due = now + timer.interval
                    else timers[id] = nil; timerCount = timerCount - 1 end
                    local ok, err = pcall(timer.callback, id)
                    if not ok then
                        if timers[id] then timers[id] = nil; timerCount = timerCount - 1 end
                        Log('Timer error: ' .. tostring(err))
                    end
                end
            end
        end)
    end
    return nextTimer
end
function Script.After(ms, callback) return addTimer(ms, callback, false) end
function Script.Every(ms, callback) return addTimer(ms, callback, true) end
function Script.CancelTimer(id)
    if not timers[id] then return false end
    timers[id] = nil; timerCount = timerCount - 1
    return true
end
for _, kind in ipairs({'window', 'text', 'button', 'checkbox', 'slider', 'input', 'combo', 'progress', 'separator', 'sameline'}) do
    local method = kind:sub(1, 1):upper() .. kind:sub(2)
    if kind == 'sameline' then method = 'SameLine' end
    UI[method] = function(id, props) return UI.Create(kind, id, props or {}) end
end
for _, kind in ipairs({'container', 'panel', 'text', 'button', 'image', 'item', 'checkbox', 'progress'}) do
    local method = kind:sub(1, 1):upper() .. kind:sub(2)
    Proton[method] = function(id, props) return Proton.Create(kind, id, props or {}) end
end

-- Script callbacks stay on this Lua worker. Native attachment/removal is queued.
local attachComponent, detachComponent = Proton.AddComponent, Proton.RemoveComponent
local definitions, components, nextComponent, componentCount, definitionCount = {}, {}, 0, 0, 0
local function componentKey(id, name)
    assert(type(id)=='string' and #id>=1 and #id<=64 and not id:find('[^%w_-]'), 'Invalid entity ID')
    assert(type(name)=='string' and #name>=1 and #name<=64 and not name:find('[^%w_-]'), 'Invalid component name')
    return id .. '|' .. name
end
function Proton.DefineComponent(name, definition)
    componentKey('check', name)
    assert(type(definition)=='table', 'Component definition must be a table')
    assert(not definitions[name], 'Component type is already defined')
    assert(definitionCount<64, 'Component type limit is 64 per script')
    local copy = {interval=definition.interval or 16}
    assert(type(copy.interval)=='number' and copy.interval==copy.interval and copy.interval>=1 and copy.interval<=60000,
        'Component interval must be 1..60000 milliseconds')
    for key, value in pairs(definition) do
        assert(key=='interval' or key=='onAdd' or key=='onUpdate' or key=='onEvent' or key=='onRemove',
            'Unsupported component definition field: ' .. tostring(key))
        if key~='interval' then assert(type(value)=='function', 'Component callback must be a function'); copy[key]=value end
    end
    definitions[name]=copy
    definitionCount=definitionCount+1
    return true
end
local function componentList()
    local list={}
    for _, record in pairs(components) do list[#list+1]=record end
    return list
end
local function requestDetach(record)
    if record.stopping then return false end
    if not detachComponent(record.id, record.name, record.token) then return false end
    record.stopping=true
    return true
end
local function invokeComponent(record, callback, ...)
    local fn=record.definition[callback]
    if not fn then return end
    local ok, err=pcall(fn, record.instance, ...)
    if not ok then
        Log('Component ' .. record.name .. ' on ' .. record.id .. ' (' .. callback .. '): ' .. tostring(err))
        if callback~='onRemove' then
            record.instance.enabled=false
            record.failed=true
            requestDetach(record)
        end
    end
end
function Proton.AddComponent(id, name, state)
    local key=componentKey(id, name)
    assert(definitions[name], 'Define the component type first')
    assert(not components[key], 'Component is already attached or pending removal')
    assert(componentCount<64, 'Component instance limit is 64 per script')
    assert(state==nil or type(state)=='table', 'Component state must be a table')
    local attached=0
    for _, record in pairs(components) do if record.id==id then attached=attached+1 end end
    assert(attached<8, 'Component instance limit is 8 per entity')
    assert(nextComponent<2147483647, 'Component generations exhausted; restart the script')
    nextComponent=nextComponent+1
    local instance={id=id, name=name, enabled=true, attached=false, state={}}
    for k,v in pairs(state or {}) do instance.state[k]=v end
    local record={id=id, name=name, token=nextComponent, definition=definitions[name], instance=instance}
    function instance:Get() return Proton.Get(record.id) end
    function instance:Set(properties) return Proton.Set(record.id, properties) end
    function instance:Animate(options) return Proton.Animate(record.id, options) end
    function instance:Remove() return requestDetach(record) end
    if not attachComponent(id, name, record.token) then return false end
    components[key]=record
    componentCount=componentCount+1
    return instance
end
function Proton.GetComponent(id, name)
    local record=components[componentKey(id, name)]
    return record and record.instance or nil
end
function Proton.RemoveComponent(id, name)
    local record=components[componentKey(id, name)]
    return record and requestDetach(record) or false
end
AddHook('OnProtonComponent', '__lua_components_lifecycle', function(id, name, token, event, reason)
    local key=id .. '|' .. name
    local record=components[key]
    if not record or record.token~=token then return end -- Ignore late events for an old attachment.
    if event=='added' then
        record.added=true
        record.instance.attached=true
        record.last=Script.GetTime()
        if not record.stopping then invokeComponent(record, 'onAdd') end
    elseif event=='removed' or event=='failed' then
        components[key]=nil
        componentCount=componentCount-1
        record.instance.attached=false
        record.stopping=true
        if event=='failed' then Log('Component attachment failed: ' .. id .. '/' .. name .. ': ' .. reason) end
        invokeComponent(record, 'onRemove', event=='failed' and ('attach_failed: ' .. reason) or (reason~='' and reason or 'removed'))
    end
end)
AddHook('OnUpdate', '__lua_components_update', function()
    local now=Script.GetTime()
    for _, record in ipairs(componentList()) do
        if record.failed and not record.stopping then requestDetach(record) end
        if record.added and not record.stopping and not record.failed then
            if not record.instance.enabled then record.last=now
            elseif now-record.last>=record.definition.interval then
                local dt=math.min(250, now-record.last)
                record.last=now
                invokeComponent(record, 'onUpdate', dt)
            end
        end
    end
end)
AddHook('OnProtonEvent', '__lua_components_input', function(id, event, value)
    for _, record in ipairs(componentList()) do
        if record.id==id and record.added and not record.stopping and not record.failed and record.instance.enabled then
            invokeComponent(record, 'onEvent', event, value)
        end
    end
end)
