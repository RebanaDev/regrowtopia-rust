-- POCKET UNIVERSE -- an interactive, entirely local observatory.
-- Run once, close the developer menu, and click a planet or engage the warp drive.
-- Hold/drag in space to bend starlight. X closes; the launcher opens it again.
-- Uses native Proton UI/items and atomically published Render overlays. No assets or packets.
local screen=Client.GetScreen()
local W,H=screen.width-24,screen.height-24
assert(W>=640 and H>=440,"Pocket Universe needs at least 664 x 464 logical pixels")
local OX,OY=12,12
local cx,cy=W*.5,80+(H-188)*.48
local radius=math.min(W*.39,(H-188)*.79)
local TAU=math.pi*2
local function color(r,g,b,a) return b*16777216+g*65536+r*256+(a or 255) end
local function set(id,p) assert(Proton.Set(id,p),"Pocket Universe: command queue full") end
local function animate(id,p) assert(Proton.Animate(id,p),"Pocket Universe: animation queue full") end
local function text(id,x,y,value,scale)
    assert(Proton.Text(id,{parent="universe",x=x,y=y,text=value,fontScale=scale or .55}))
end
local function button(id,x,w,value)
    assert(Proton.Button(id,{parent="universe",x=x,y=H-57,width=w,height=36,text=value,
        fontScale=.54,color=0xccb887ff,borderColor=0xccb887ff}))
end
assert(Proton.Button("launch_universe",{x=screen.width/2-120,y=screen.height/2-18,
    width=240,height=36,text="Open Pocket Universe",visible=false,fontScale=.55}))
assert(Proton.Panel("universe",{x=OX,y=OY,width=W,height=H,modal=true,
    color=color(7,17,34,248),borderColor=0xccb887ff}))
text("title",22,14,"`wPOCKET UNIVERSE",.92)
text("subtitle",23,47,"`oFour tiny worlds. One wildly overqualified dirt block.",.49)
assert(Proton.Button("exit",{parent="universe",x=W-56,y=16,width=34,height=34,
    text="X",fontScale=.6,color=0xccb887ff,borderColor=0xccb887ff}))
assert(Proton.Panel("deck",{parent="universe",x=14,y=H-115,width=W-28,height=101,
    color=color(39,125,159,210),borderColor=0xccb887ff}))
text("readout",25,H-106,"`wOBSERVATORY ONLINE",.58)
text("detail",25,H-82,"`oClick a world. Hold in space to bend the stars.",.46)
local bw=math.floor((W-70)/3)
button("warp",24,bw,"Engage warp")
button("pause",35+bw,bw,"Pause orbits")
button("reset",46+2*bw,bw,"Reset view")
assert(Proton.Progress("fuel",{parent="universe",x=W-168,y=H-102,width=140,height=11,value=1}))
assert(Proton.Item("sun",{parent="universe",x=cx-24,y=cy-24,itemID=242,frameType=-1,scaleX=1.5,scaleY=1.5}))
animate("sun",{property="scale",scaleX=1.8,scaleY=1.8,duration=1500,loop="pingpong"})
local planets={
    {name="DIRT PRIME",item=2,r=.38,speed=.75,phase=0,rgb={120,234,200},fact="A thriving economy based entirely on dirt."},
    {name="ROCK BOTTOM",item=8,r=.58,speed=-.47,phase=2,rgb={145,191,255},fact="The rent is low. The gravity is negotiable."},
    {name="LAVA LOUNGE",item=4,r=.78,speed=.31,phase=4,rgb={255,151,96},fact="Five stars. Absolutely terrible swimming pool."},
    {name="DOOR TO NOWHERE",item=6,r=1,speed=-.21,phase=1,rgb={225,156,255},fact="Please knock before entering another dimension."}
}
for i,p in ipairs(planets) do
    assert(Proton.Item("planet_"..i,{parent="universe",x=cx,y=cy,itemID=p.item,
        frameType=-1,scaleX=1,scaleY=1,clickable=true}))
end
-- Deterministic pools keep entity and drawing counts constant, however long the show runs.
local seed=7319
local function random() seed=(seed*16807)%2147483647; return seed/2147483647 end
local stars={}
for i=1,88 do stars[i]={angle=random()*TAU,depth=.08+random()*.92,bright=100+random()*150} end
local dust={}
for i=1,28 do dust[i]={angle=random()*TAU,r=.1+random()*.9,speed=.3+random()} end
local open,paused,selected,holding=true,false,0,false
local clock,orbit,energy,warp,travel=0,0,1,0,0
local mouseX,mouseY,lensX,lensY=cx,cy,cx,cy
local tiltX,tiltY=0,0
local input=Input.GetTypes()
local lastTime=Script.GetTime()
local function inside(x,y) return x>OX+18 and x<OX+W-18 and y>OY+76 and y<OY+H-125 end
Script.On("OnInput","universe_pointer",function(kind,x,y)
    if not open then return end
    if kind==input.PointerUp then holding=false
    elseif kind==input.PointerDown and inside(x,y) then holding=true; mouseX=x-OX; mouseY=y-OY
    elseif (kind==input.PointerMove or kind==input.PointerDrag) and inside(x,y) then mouseX=x-OX; mouseY=y-OY end
end)
local function summary()
    if selected>0 then
        set("readout",{text="`w"..planets[selected].name})
        set("detail",{text="`o"..planets[selected].fact})
    else
        set("readout",{text="`wOBSERVATORY ONLINE"})
        set("detail",{text="`oClick a world. Hold in space to bend the stars."})
    end
end
Script.On("OnProtonEvent","universe_controls",function(id,event)
    if event~="click" then return end
    if id=="exit" then
        open=false; holding=false
        set("universe",{visible=false,recursive=true}); Render.Clear()
        set("launch_universe",{visible=true}); return
    elseif id=="launch_universe" then
        open=true; lastTime=Script.GetTime()
        set("launch_universe",{visible=false}); set("universe",{visible=true,recursive=true}); return
    end
    if not open then return end
    local index=tonumber(id:match("^planet_(%d+)$"))
    if index and planets[index] then selected=index; summary()
    elseif id=="warp" and energy>=1 and warp<=0 then
        warp=4.5; energy=0
        set("warp",{enabled=false,text="Warp active"})
        set("readout",{text="`wHOLD ON TO YOUR WORLD LOCKS"})
        set("detail",{text="`oReality is a suggestion. Enjoy the ride."})
    elseif id=="pause" then
        paused=not paused; set("pause",{text=paused and "Resume orbits" or "Pause orbits"})
    elseif id=="reset" then
        orbit=0; selected=0; mouseX=cx; mouseY=cy; holding=false; summary()
    end
end)
Script.On("OnProtonResult","universe_errors",function(id,operation,success,reason)
    if success==0 then Log("Pocket Universe: "..id.." / "..operation..": "..reason) end
end)
local function line(x,y,x2,y2,rgb,a,thickness)
    Render.Line({x=OX+x,y=OY+y,x2=OX+x2,y2=OY+y2,r=rgb[1],g=rgb[2],b=rgb[3],a=a,thickness=thickness or 1})
end
local function circle(x,y,r,rgb,a,filled,thickness)
    Render.Circle({x=OX+x,y=OY+y,radius=r,r=rgb[1],g=rgb[2],b=rgb[3],a=a,filled=filled or false,thickness=thickness or 1})
end
local function point(angle,r)
    return cx+math.cos(angle)*r+tiltX,cy+math.sin(angle)*r*.37+tiltY
end
local function paint(dt)
    clock=clock+dt
    if not paused then orbit=orbit+dt end
    local wasWarp=warp>0
    warp=math.max(0,warp-dt)
    if wasWarp and warp==0 then summary() end
    if warp==0 then energy=math.min(1,energy+dt*.18) end
    local drive=warp>0 and math.sin((1-warp/4.5)*math.pi)^2 or 0
    travel=travel+dt*(1+drive*900)
    tiltX=tiltX+((mouseX-cx)*.045-tiltX)*math.min(1,dt*4)
    tiltY=tiltY+((mouseY-cy)*.035-tiltY)*math.min(1,dt*4)
    lensX=lensX+(mouseX-lensX)*math.min(1,dt*8)
    lensY=lensY+(mouseY-lensY)*math.min(1,dt*8)
    local left,right,top,bottom=20,W-20,77,H-125
    Render.Begin()
    -- Radial depth projection becomes long hyperspace trails under warp.
    for _,s in ipairs(stars) do
        s.depth=s.depth-dt*(.035+drive*.8)
        if s.depth<.04 then s.depth=.96; s.angle=random()*TAU end
        local reach=(1-s.depth)^1.8
        local x=cx+math.cos(s.angle)*reach*W*.72
        local y=cy+math.sin(s.angle)*reach*H*.72
        if holding then
            local dx,dy=x-lensX,y-lensY
            local pull=math.min(.45,950/(dx*dx+dy*dy+400))
            x=x+dy*pull; y=y-dx*pull
        end
        local tail=.005+drive*.16
        local x2=x+(x-cx)*tail; local y2=y+(y-cy)*tail
        if x>left and x<right and y>top and y<bottom and x2>left and x2<right and y2>top and y2<bottom then
            line(x,y,x2,y2,{150+drive*90,200,255},math.floor(s.bright),1+drive)
        end
    end
    -- The item planets sit inside wireframe orbits, with scale providing depth.
    for i,p in ipairs(planets) do
        local r=radius*p.r
        local previousX,previousY=point(0,r)
        for j=1,36 do
            local x,y=point(j*TAU/36,r)
            line(previousX,previousY,x,y,p.rgb,i==selected and 150 or 44)
            previousX,previousY=x,y
        end
        local angle=p.phase+orbit*p.speed
        local x,y=point(angle,r)
        local scale=.75+(math.sin(angle)+1)*.2
        local pulse=i==selected and (1+math.sin(clock*4)*.08) or 1
        scale=scale*pulse
        set("planet_"..i,{x=x-16*scale,y=y-16*scale,scaleX=scale,scaleY=scale})
        circle(x,y,22*scale,p.rgb,i==selected and 150 or 55,false)
        if i==selected then
            circle(x,y,28*scale,p.rgb,80,false)
            Render.Text({x=OX+x-35,y=OY+y+30,text=p.name,r=p.rgb[1],g=p.rgb[2],b=p.rgb[3],a=235})
        end
    end
    -- A soft corona and orbiting motes leave the native world-lock sun visible.
    for i=1,5 do circle(cx,cy,30+i*6+math.sin(clock*2)*3,{255,210,110},65-i*10,false,2) end
    for _,d in ipairs(dust) do
        local a=d.angle+clock*d.speed
        local x,y=point(a,42+d.r*29)
        line(x,y,x+math.cos(a+1.5)*5,y+math.sin(a+1.5)*3,{255,220,140},140)
    end
    if holding then
        for i=1,4 do circle(lensX,lensY,12+i*8+math.sin(clock*3+i)*3,{135,235,255},125-i*23,false,2) end
        Render.Text({x=OX+lensX+24,y=OY+lensY-12,text="GRAVITY LENS",r=145,g=235,b=255,a=230})
    end
    if drive>0 then
        -- Expanding jump rings, rather than a full-screen flash.
        for i=1,4 do
            local r=((clock*.7+i/4)%1)*radius*1.4
            if r>4 then circle(cx,cy,r,{130,210,255},math.floor(100*drive*(1-r/(radius*1.4))),false,1+drive*2) end
        end
        Render.Text({x=OX+24,y=OY+84,text=string.format("WARP %.0f%% | %.0f light blocks",drive*100,travel),r=170,g=225,b=255,a=240})
    else
        Render.Text({x=OX+24,y=OY+84,text=paused and "TIME HELD / SPACE STILL BREATHES" or "LIVE ORBITAL TELEMETRY",r=130,g=185,b=210,a=180})
    end
    Render.Present()
    set("fuel",{value=energy})
    set("warp",{enabled=energy>=1 and warp==0,text=warp>0 and "Warp active" or energy<1 and "Recharging..." or "Engage warp"})
end
Script.Every(50,function()
    local now=Script.GetTime()
    local dt=math.min(.1,math.max(0,(now-lastTime)/1000)); lastTime=now
    if open then paint(dt) end
end)
Sleep(-1)
