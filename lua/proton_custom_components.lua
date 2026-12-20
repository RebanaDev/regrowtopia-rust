-- Reuse one custom component type on two real native Proton item entities.
-- Click either item to change its speed. The button pauses/resumes its callbacks.
Proton.DefineComponent("Hover", {
    interval=30,
    onAdd=function(self)
        self.state.elapsed=0
        self.state.fast=false
        Log("Attached Hover to " .. self.id)
    end,
    onUpdate=function(self, dt)
        local s=self.state
        s.elapsed=s.elapsed+dt*(s.fast and 0.008 or 0.003)
        self:Set({y=s.baseY+math.sin(s.elapsed+s.phase)*20})
    end,
    onEvent=function(self, event)
        if event=="click" then
            self.state.fast=not self.state.fast
            local scale=self.state.fast and 1.8 or 1.2
            self:Animate({property="scale", scaleX=scale, scaleY=scale, duration=300})
        end
    end,
    onRemove=function(self, reason)
        Log("Detached Hover from " .. self.id .. ": " .. reason)
    end
})

Proton.Panel("demo", {x=80,y=110,width=360,height=230})
Proton.Text("title", {parent="demo",x=16,y=12,text="`wCustom component playground",fontScale=0.7})
Proton.Text("hint", {parent="demo",x=16,y=45,text="`oClick the dirt to speed it up!",fontScale=0.55})
Proton.Item("left", {parent="demo",x=80,y=110,itemID=2,clickable=true,scaleX=1.2,scaleY=1.2})
Proton.Item("right", {parent="demo",x=230,y=110,itemID=2,clickable=true,scaleX=1.2,scaleY=1.2})
Proton.Button("pause", {parent="demo",x=16,y=176,width=328,height=38,text="Pause custom components"})

local left=Proton.AddComponent("left", "Hover", {baseY=110,phase=0})
local right=Proton.AddComponent("right", "Hover", {baseY=110,phase=math.pi})
assert(left and right, "Could not queue custom components")
Script.On("OnProtonEvent", "pause_components", function(id,event)
    if id=="pause" and event=="click" then
        left.enabled=not left.enabled
        right.enabled=left.enabled
        Proton.Set("pause", {text=left.enabled and "Pause custom components" or "Resume custom components"})
    end
end)
-- Proton.GetComponent("left","Hover").state is the same private Lua state as left.state.
-- Proton.RemoveComponent("left","Hover") detaches only the custom component.
Sleep(-1)
