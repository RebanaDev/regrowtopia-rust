-- SOFT LANDING: a native-Proton custom dialog and animation example.
-- Run in Executor, then close the developer menu. Only X or Cancel closes it.
-- Apply is a local UI demonstration: it does not change game settings or contact a server.
local screen=Client.GetScreen()
local W,H=math.min(610,screen.width-36),math.min(420,screen.height-36)
assert(W>=500 and H>=380,"This demo needs a window at least 536 x 416 logical pixels")
local X,Y=(screen.width-W)/2,(screen.height-H)/2
local function color(r,g,b,a) return b*16777216+g*65536+r*256+(a or 255) end
-- Match GenericDialogMenu's blue fill and Config.hpp's BorderColor.
-- Proton uses the same packed 0xBBGGRRAA colors and game border textures.
local frame,fill=0xccb887ff,0x9f7d27d2
local row,muted,selected=color(42,108,133,210),color(39,91,114),color(75,151,177)
local ocean,sunset=color(135,184,204),color(242,207,125)
local accent=ocean
local motion,warm=true,false
local phase,tab,changing="closed","overview",false
local generation,tabEpoch,saveEpoch,toastEpoch=0,0,0,0
local saving=nil
local function duration(ms) return motion and ms or 1 end
local function set(id,props) assert(Proton.Set(id,props),"Native command queue full") end
local function tree(id,props) props.recursive=true; set(id,props) end
local function tween(id,props)
    props.duration=duration(props.duration or 250)
    if props.delay then props.delay=motion and props.delay or 0 end
    assert(Proton.Animate(id,props),"Native animation queue full")
end
local function later(ms,callback,keepDelay)
    local token=generation
    Script.After(keepDelay and ms or duration(ms),function() if generation==token then callback() end end)
end
local function panel(id,parent,x,y,w,h,tint,visible,clickable,border)
    assert(Proton.Panel(id,{parent=parent or "",x=x,y=y,width=w,height=h,color=tint,
        borderColor=border or color(91,153,175),visible=visible~=false,clickable=clickable or false}))
end
local function text(id,parent,x,y,value,scale,visible)
    assert(Proton.Text(id,{parent=parent,x=x,y=y,text=value,fontScale=scale or 0.55,visible=visible~=false}))
end
local function button(id,parent,x,y,w,value,visible)
    assert(Proton.Button(id,{parent=parent or "",x=x,y=y,width=w,height=36,text=value,
        fontScale=0.55,color=frame,borderColor=frame,visible=visible~=false}))
end

button("reopen",nil,screen.width/2-110,screen.height/2-18,220,"Open Soft Landing")
panel("veil",nil,0,0,screen.width,screen.height,color(0,0,0,170),false,true,color(0,0,0,170))
panel("shadow",nil,X+7,Y+13,W,H,color(0,0,0,90),false,false,color(0,0,0,90))
panel("shell",nil,X,Y,W,H,fill,false,false,frame)
set("shell",{modal=true})
assert(Proton.Container("common",{parent="shell",visible=false}))
assert(Proton.Container("overview",{parent="shell",x=22,y=134,visible=false}))
assert(Proton.Container("preferences",{parent="shell",x=22,y=134,visible=false}))
text("eyebrow","common",22,14,"`oCLIENT PREFERENCES",0.43,false)
text("heading","common",22,36,"`wSoft Landing",0.95,false)
button("close","common",W-58,20,36,"X",false)
button("tab_overview","common",22,82,130,"Overview",false)
button("tab_preferences","common",162,82,150,"Preferences",false)
panel("underline","common",22,119,130,3,accent,false,false,accent)
assert(Proton.Progress("save_progress",{parent="common",x=22,y=H-78,width=W-44,height=10,value=0,visible=false}))
button("cancel","common",22,H-57,128,"Cancel",false)
button("apply","common",W-196,H-57,174,"Apply changes",false)

text("intro","overview",0,0,"`oMake yourself at home. Keep it smooth.",0.55,false)
assert(Proton.Item("hero",{parent="overview",x=10,y=38,itemID=2,frameType=-1,
    scaleX=1.65,scaleY=1.65,visible=false}))
text("hero_title","overview",83,41,"`wYour world, your style.",0.7,false)
text("hero_detail","overview",83,71,"`oA little dirt. A little polish. All native.",0.47,false)
local metricW=math.floor((W-64)/3)
for i,info in ipairs({{"LOCAL","No network calls"},{"NATIVE","Game components"},{"SMOOTH","Eased transitions"}}) do
    local id="metric_"..i
    panel(id,"overview",(i-1)*(metricW+10),106,metricW,58,row,false)
    text(id.."_value",id,10,7,"`w"..info[1],0.68,false)
    text(id.."_label",id,10,34,"`o"..info[2],0.4,false)
end

text("prefs_title","preferences",0,0,"`oChoose your style. These are local previews.",0.53,false)
for i,info in ipairs({{"motion","Motion details","Smooth or instant transitions"},
    {"accent","Accent palette","Classic blue or warm gold"}}) do
    local id=info[1].."_row"
    panel(id,"preferences",0,38+(i-1)*68,W-44,56,row,false)
    text(info[1].."_title",id,12,7,"`w"..info[2],0.6,false)
    text(info[1].."_detail",id,12,32,"`o"..info[3],0.43,false)
    panel(info[1].."_switch",id,W-126,14,60,28,i==1 and accent or muted,false,true)
    panel(info[1].."_thumb",info[1].."_switch",i==1 and 33 or 3,3,22,22,color(236,244,247),false)
end
panel("toast","shell",22,H-112,W-44,34,color(49,118,125,235),false,false,frame)
text("toast_label","toast",11,7,"`oPreview applied. Looking good!",0.53,false)

local function heroPulse()
    Proton.StopAnimation("hero","scale")
    set("hero",{scaleX=1.65,scaleY=1.65})
    if motion and phase~="closing" and phase~="closed" then
        tween("hero",{property="scale",scaleX=1.82,scaleY=1.82,duration=1100,loop="pingpong"})
    end
end
local function tabStyle()
    set("tab_overview",{color=tab=="overview" and selected or muted})
    set("tab_preferences",{color=tab=="preferences" and selected or muted})
    set("apply",{color=accent})
    set("underline",{color=accent,borderColor=accent})
end
local function showToast()
    toastEpoch=toastEpoch+1
    local epoch=toastEpoch
    tree("toast",{visible=true,alpha=0})
    set("toast",{x=22,y=H-100})
    tween("toast",{property="position",x=22,y=H-112,duration=260,ease="easeOut"})
    tween("toast",{property="alpha",alpha=1,duration=200,recursive=true})
    later(2200,function()
        if toastEpoch~=epoch then return end
        tween("toast",{property="alpha",alpha=0,duration=200,recursive=true})
        later(220,function() if toastEpoch==epoch then tree("toast",{visible=false}) end end)
    end,true)
end
local function openDialog()
    if phase~="closed" then return end
    generation=generation+1
    phase="opening"; changing=false; saving=nil
    set("reopen",{visible=false})
    tree("shell",{enabled=true})
    set("shell",{visible=true,x=X,y=Y+24,alpha=0})
    set("shadow",{visible=true,x=X+7,y=Y+37,alpha=0})
    set("veil",{visible=true,alpha=0})
    tree("common",{visible=true,alpha=0})
    tree("overview",{visible=tab=="overview",alpha=0})
    tree("preferences",{visible=tab=="preferences",alpha=0})
    tree("toast",{visible=false})
    set("save_progress",{visible=false,value=0})
    set("apply",{text="Apply changes"})
    tabStyle()
    tween("veil",{property="alpha",alpha=0.78,duration=220})
    tween("shadow",{property="position",x=X+7,y=Y+13,duration=360,ease="easeOut"})
    tween("shadow",{property="alpha",alpha=1,duration=260})
    tween("shell",{property="position",x=X,y=Y,duration=360,ease="easeOut"})
    tween("shell",{property="alpha",alpha=1,duration=260})
    tween("common",{property="alpha",alpha=1,duration=230,delay=50,recursive=true})
    tween(tab,{property="alpha",alpha=1,duration=260,delay=100,recursive=true})
    if tab=="overview" then
        for i=1,3 do
            set("metric_"..i,{x=(i-1)*(metricW+10),y=118})
            tween("metric_"..i,{property="position",x=(i-1)*(metricW+10),y=106,duration=280,delay=90+i*40,ease="easeOut"})
        end
    end
    heroPulse()
    later(420,function() phase="open" end)
end
local function closeDialog()
    if phase=="closed" or phase=="closing" then return end
    generation=generation+1; saveEpoch=saveEpoch+1
    phase="closing"; changing=false; saving=nil
    Proton.StopAnimation("hero")
    tween("shell",{property="alpha",alpha=0,duration=200,recursive=true})
    tween("shell",{property="position",x=X,y=Y+18,duration=230,ease="smooth"})
    tween("shadow",{property="alpha",alpha=0,duration=180})
    tween("veil",{property="alpha",alpha=0,duration=230})
    later(250,function()
        tree("shell",{visible=false})
        set("shadow",{visible=false}); set("veil",{visible=false})
        phase="closed"
        set("reopen",{visible=true,alpha=0})
        tween("reopen",{property="alpha",alpha=1,duration=180})
    end)
end
local function switchTab(nextTab)
    if phase~="open" or changing or tab==nextTab then return end
    changing=true; tabEpoch=tabEpoch+1
    local epoch=tabEpoch
    local old=tab; tab=nextTab
    local x=tab=="overview" and 22 or 162
    tween("underline",{property="position",x=x,y=119,duration=260,ease="smooth"})
    tween("underline",{property="size",width=tab=="overview" and 130 or 150,height=3,duration=260})
    tween(old,{property="alpha",alpha=0,duration=140,recursive=true})
    tween(old,{property="position",x=10,y=134,duration=180})
    tree(tab,{visible=true,alpha=0})
    set(tab,{x=36,y=134})
    tween(tab,{property="alpha",alpha=1,duration=220,delay=65,recursive=true})
    tween(tab,{property="position",x=22,y=134,duration=280,ease="easeOut"})
    tabStyle()
    later(300,function()
        if tabEpoch~=epoch then return end
        tree(old,{visible=false})
        set(old,{x=22,y=134})
        changing=false
    end)
end
local function apply()
    if phase~="open" or saving then return end
    saveEpoch=saveEpoch+1
    saving={start=Script.GetTime(),epoch=saveEpoch}
    set("apply",{enabled=false,text="Applying..."})
    set("save_progress",{visible=true,value=0,alpha=0})
    tween("save_progress",{property="alpha",alpha=1,duration=150})
end

Script.On("OnProtonEvent","soft_landing_controls",function(id,event)
    if event~="click" then return end
    if id=="reopen" then openDialog(); return end
    -- Only explicit close controls dismiss this dialog. The veil consumes empty
    -- clicks but never triggers dismissal, regardless of native event ordering.
    if id=="close" or id=="cancel" then closeDialog(); return end
    if phase~="open" then return end
    if id=="tab_overview" then switchTab("overview")
    elseif id=="tab_preferences" then switchTab("preferences")
    elseif id=="apply" then apply()
    elseif id=="motion_switch" and not changing then
        motion=not motion
        set("motion_switch",{color=motion and accent or muted})
        tween("motion_thumb",{property="position",x=motion and 33 or 3,y=3,duration=190})
        heroPulse()
    elseif id=="accent_switch" and not changing then
        warm=not warm; accent=warm and sunset or ocean
        set("accent_switch",{color=warm and accent or muted})
        if motion then set("motion_switch",{color=accent}) end
        tween("accent_thumb",{property="position",x=warm and 33 or 3,y=3,duration=190})
        tabStyle()
    end
end)
Script.On("OnProtonResult","soft_landing_errors",function(id,operation,success,reason)
    if success==0 then Log("Soft Landing: "..id.." / "..operation..": "..reason) end
end)
Script.Every(30,function()
    if not saving or phase~="open" then return end
    local progress=math.min(1,(Script.GetTime()-saving.start)/950)
    set("save_progress",{value=progress})
    if progress>=1 then
        local epoch=saving.epoch
        saving=nil
        set("apply",{enabled=true,text="Apply changes"})
        tween("save_progress",{property="alpha",alpha=0,duration=180})
        later(200,function() if saveEpoch==epoch then set("save_progress",{visible=false}) end end)
        showToast()
    end
end)
openDialog()
Sleep(-1)
