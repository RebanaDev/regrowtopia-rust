-- DIRT DEPARTMENT: a tiny native-Proton arcade game.
-- Run in Executor, close the developer menu, then click CLOCK IN.
-- Click dirt, avoid lava, grab golden dirt. Three mistakes end your shift.
-- Everything is local; stopping the script removes the entire game.

local screen=Client.GetScreen()
local width=math.min(620,screen.width-24)
local height=math.min(480,screen.height-24)
local cell=math.floor(math.min(80,(height-228)/3,(width-64)/3))
assert(cell>=36,"Dirt Department needs a larger game window")
local gap=10
local gridX=(width-cell*3-gap*2)/2
local slots={}
local phase="ready"
local clock,remaining,spawnIn,hudIn=0,45000,0,0
local score,best,lives,streak,total,bonusUntil=0,0,3,0,0,0
local bannerUntil=0

local function rgba(r,g,b,a)
    return b*16777216+g*65536+r*256+(a or 255)
end
local idle=rgba(27,57,69,235)
local dirt=rgba(72,128,82)
local lava=rgba(180,55,55)
local gold=rgba(197,151,39)

local function message(text,duration)
    bannerUntil=clock+(duration or 1500)
    Proton.Set("notice",{text=text})
end
local function hud()
    local multiplier=math.min(5,1+math.floor(streak/4))
    Proton.Set("score",{text="`wScore: "..score.."   `oBest: "..best})
    Proton.Set("stats",{text="`wLives: "..lives.."   Combo: x"..multiplier.."   Time: "..math.ceil(remaining/1000)})
    Proton.Set("time",{value=math.min(1,remaining/45000)})
end
local function clearSlot(slot)
    slot.active=false
    Proton.StopAnimation(slot.icon)
    Proton.Set(slot.icon,{visible=false,alpha=1,scaleX=1,scaleY=1})
    Proton.Set(slot.label,{text=""})
    Proton.Set(slot.id,{color=idle})
end
local function finish()
    phase="over"
    best=math.max(best,score)
    for _,slot in ipairs(slots) do clearSlot(slot) end
    local verdict=score>=150 and "`2PROMOTED: EXECUTIVE DIRT DIRECTOR"
        or score>=60 and "`9Solid work. Your bonus is more dirt."
        or "`oPerformance review: needs more dirt."
    message(verdict,999999)
    Proton.Set("start",{text="ANOTHER SHIFT?"})
    Proton.Set("pause",{enabled=false,text="Break time"})
    hud()
end
local function mistake(text)
    lives=lives-1
    streak=0
    message(text,1600)
    if lives<=0 then finish() else hud() end
end

local function hit(index)
    if phase~="playing" then return end
    local slot=slots[index]
    if not slot.active then return end
    local kind=slot.kind
    clearSlot(slot) -- Retire it before another queued click can score it twice.
    if kind=="lava" then
        mistake("`4That was lava. HR has been notified.")
        return
    end
    streak=streak+1
    total=total+1
    local multiplier=math.min(5,1+math.floor(streak/4))
    local points=(kind=="gold" and 10 or 2)*multiplier
    if clock<bonusUntil then points=points*2 end
    score=score+points
    if streak%10==0 then
        bonusUntil=clock+4500
        remaining=math.min(55000,remaining+3000)
        message("`6OVERTIME! DOUBLE POINTS + 3 SECONDS",2200)
    elseif kind=="gold" then
        message("`6GOLDEN DIRT! +"..points.." imaginary wages",1200)
    else
        message("`2+"..points.."   Extremely professional clicking.",650)
    end
    Proton.Set(slot.label,{text="`w+"..points,alpha=1,y=cell-24})
    Proton.Animate(slot.label,{property="position",x=8,y=4,duration=450,ease="easeOut"})
    Proton.Animate(slot.label,{property="alpha",alpha=0,duration=450})
    best=math.max(best,score)
    hud()
end

local function spawn()
    local free,active={},0
    for _,slot in ipairs(slots) do
        if slot.active then active=active+1 else free[#free+1]=slot end
    end
    if #free==0 or active>=4 then return end
    local slot=free[math.random(1,#free)]
    local roll=math.random(1,100)
    slot.kind=roll<=24 and "lava" or roll>=89 and "gold" or "dirt"
    slot.active=true
    local difficulty=math.min(1,total/40+clock/90000)
    slot.expires=clock+1700-difficulty*650
    Proton.StopAnimation(slot.label)
    Proton.Set(slot.label,{text=slot.kind=="lava" and "`wNOPE!" or slot.kind=="gold" and "`wGOLD!" or "`wDIRT!",
        x=8,y=cell-24,alpha=1})
    Proton.Set(slot.id,{color=slot.kind=="lava" and lava or slot.kind=="gold" and gold or dirt})
    Proton.StopAnimation(slot.icon)
    Proton.Set(slot.icon,{itemID=slot.kind=="lava" and 4 or 2,visible=true,
        x=(cell-32)/2,y=8,alpha=0.3,scaleX=0.65,scaleY=0.65})
    Proton.Animate(slot.icon,{property="scale",scaleX=1,scaleY=1,duration=130,ease="easeOut"})
    Proton.Animate(slot.icon,{property="alpha",alpha=1,duration=130})
    if slot.kind=="gold" then
        Proton.Animate(slot.icon,{property="position",x=(cell-32)/2,y=14,duration=180,loop="pingpong"})
    end
end

local function start()
    for _,slot in ipairs(slots) do clearSlot(slot) end
    phase="playing"
    clock,remaining,spawnIn,hudIn=0,45000,250,0
    score,lives,streak,total,bonusUntil=0,3,0,0,0
    message("`2Your shift starts now. Do not collect the lava!",2000)
    Proton.Set("start",{text="RESTART SHIFT"})
    Proton.Set("pause",{text="Coffee break",enabled=true})
    hud()
end

Proton.DefineComponent("DirtTarget",{
    onEvent=function(self,event)
        if event=="click" then hit(self.state.index) end
    end
})
Proton.DefineComponent("ShiftSupervisor",{
    interval=33,
    onUpdate=function(self,dt)
        if phase~="playing" then return end
        clock=clock+dt
        remaining=math.max(0,remaining-dt)
        if remaining<=0 then finish(); return end
        for _,slot in ipairs(slots) do
            if slot.active and clock>=slot.expires then
                local missed=slot.kind~="lava"
                clearSlot(slot)
                if missed then mistake("`4Missed dirt! The paperwork is piling up.") end
                if phase~="playing" then return end
            end
        end
        spawnIn=spawnIn-dt
        if spawnIn<=0 then
            spawn() -- Skip missed spawns after a hitch; never burst a backlog.
            spawnIn=math.max(310,820-clock/100-total*5)
        end
        hudIn=hudIn-dt
        if hudIn<=0 then hud(); hudIn=150 end
        if clock>=bannerUntil then
            Proton.Set("notice",{text=clock<bonusUntil and "`6OVERTIME: DOUBLE POINTS!" or "`oDirt good. Lava bad. Management unclear."})
            bannerUntil=clock+1000
        end
    end
})

Proton.Panel("department",{x=(screen.width-width)/2,y=(screen.height-height)/2,
    width=width,height=height,color=rgba(18,36,49,245)})
Proton.Text("title",{parent="department",x=18,y=10,text="`wDIRT DEPARTMENT",fontScale=0.85})
Proton.Text("score",{parent="department",x=18,y=45,text="`wScore: 0   `oBest: 0",fontScale=0.53})
Proton.Text("stats",{parent="department",x=width/2,y=45,text="`wLives: 3   Combo: x1   Time: 45",fontScale=0.48})
Proton.Progress("time",{parent="department",x=18,y=76,width=width-36,height=13,value=1})

for i=1,9 do
    local id="desk_"..i
    local slot={id=id,icon=id.."_icon",label=id.."_label",active=false}
    slots[i]=slot
    Proton.Panel(id,{parent="department",x=gridX+((i-1)%3)*(cell+gap),
        y=102+math.floor((i-1)/3)*(cell+gap),width=cell,height=cell,color=idle,clickable=true})
    Proton.Item(slot.icon,{parent=id,itemID=2,frameType=-1,x=(cell-32)/2,y=8,visible=false})
    Proton.Text(slot.label,{parent=id,x=8,y=cell-24,text="",fontScale=0.49})
    assert(Proton.AddComponent(id,"DirtTarget",{index=i}),"Could not queue a target component")
end

Proton.Text("notice",{parent="department",x=18,y=height-99,
    text="`oClick dirt. Avoid lava. Gold dirt pays extra.",fontScale=0.52})
Proton.Text("legend",{parent="department",x=18,y=height-74,
    text="`w45 seconds. 3 mistakes. Zero actual qualifications.",fontScale=0.48})
Proton.Button("start",{parent="department",x=18,y=height-47,width=(width-46)/2,
    height=34,text="CLOCK IN",fontScale=0.6})
Proton.Button("pause",{parent="department",x=width/2+5,y=height-47,width=(width-46)/2,
    height=34,text="Coffee break",fontScale=0.6,enabled=false})
assert(Proton.AddComponent("department","ShiftSupervisor"),"Could not queue the supervisor")

Script.On("OnProtonEvent","department_controls",function(id,event)
    if event~="click" then return end
    if id=="start" then start()
    elseif id=="pause" and (phase=="playing" or phase=="paused") then
        phase=phase=="playing" and "paused" or "playing"
        Proton.Set("pause",{text=phase=="paused" and "Back to work" or "Coffee break"})
        if phase=="paused" then Proton.Set("notice",{text="`9Coffee break. Your imaginary wages are safe."})
        else message("`2Back to work!",1000) end
    end
end)
Script.On("OnProtonResult","department_errors",function(id,operation,success,reason)
    if success==0 then Log("Dirt Department: "..id.." / "..operation..": "..reason) end
end)
Sleep(-1)
