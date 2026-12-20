-- GROWTOPIA UNO: standalone native-Proton card game versus a local rules-based bot.
-- Run in Executor, then close the developer menu. No LLM, server or extra assets required.
-- RULES MODEL: deliberately independent of engine objects for headless verification.
local function NewUno(random)
    local g={hands={{},{}},deck={},discard={},scores={0,0},dealer=1,round=0,revision=0}
    local colors={"R","G","B","Y"}
    random=random or function(n) return math.random(n) end
    local function other(p) return 3-p end
    local function validColor(c) return c=="R" or c=="G" or c=="B" or c=="Y" end
    function g:shuffle(cards)
        for i=#cards,2,-1 do local j=random(i); cards[i],cards[j]=cards[j],cards[i] end
    end
    function g:touch(message)
        self.revision=self.revision+1
        if message then self.message=message end
    end
    function g:one()
        if #self.deck==0 and #self.discard>1 then
            local top=table.remove(self.discard)
            self.deck=self.discard
            self.discard={top}
            self:shuffle(self.deck)
        end
        return table.remove(self.deck)
    end
    function g:take(p,n)
        local actual=0
        for _=1,n do
            local card=self:one()
            if not card then break end
            self.hands[p][#self.hands[p]+1]=card
            actual=actual+1
        end
        if self.risk and self.risk.player==p and #self.hands[p]~=1 then self.risk=nil end
        return actual
    end
    function g:hasColor(p,color,except)
        for i,c in ipairs(self.hands[p]) do if i~=except and c.color==color then return true end end
        return false
    end
    function g:bestColor(p)
        local counts={R=0,G=0,B=0,Y=0}
        for _,c in ipairs(self.hands[p]) do if c.color then counts[c.color]=counts[c.color]+1 end end
        local best="R"
        for _,c in ipairs(colors) do if counts[c]>counts[best] then best=c end end
        return best
    end
    function g:matches(c)
        local top=self.discard[#self.discard]
        return c and (not c.color or c.color==self.color or (top and c.kind==top.kind))
    end
    function g:canPlay(p,index)
        local c=self.hands[p][index]
        if self.turn~=p or (self.phase~="turn" and self.phase~="drawn") or not c then return false end
        if self.phase=="drawn" and c.id~=self.drawn then return false end
        return self:matches(c)
    end
    function g:finish()
        local winner=#self.hands[1]==0 and 1 or #self.hands[2]==0 and 2 or nil
        if not winner then return false end
        local points=0
        for _,c in ipairs(self.hands[other(winner)]) do
            points=points+(tonumber(c.kind) or (c.color and 20 or 50))
        end
        self.scores[winner]=self.scores[winner]+points
        self.winner=winner
        self.phase=self.scores[winner]>=500 and "match_over" or "round_over"
        self:touch((winner==1 and "You win" or "Bot wins").." the round! +"..points.." points.")
        return true
    end
    function g:newRound()
        self.dealer=other(self.dealer)
        self.round=self.round+1
        self.hands={{},{}}; self.deck={}; self.discard={}
        self.risk=nil; self.pending=nil; self.drawn=nil; self.winner=nil; self.blocked=0
        local id=0
        local function add(color,kind)
            id=id+1; self.deck[#self.deck+1]={id=id,color=color,kind=kind}
        end
        for _,color in ipairs(colors) do
            add(color,"0")
            for _,kind in ipairs({"1","2","3","4","5","6","7","8","9","SKIP","REV","+2"}) do
                add(color,kind); add(color,kind)
            end
        end
        for _=1,4 do add(nil,"WILD"); add(nil,"+4") end
        self:shuffle(self.deck)
        for _=1,7 do self:take(1,1); self:take(2,1) end
        local top=self:one()
        -- The opening +4 goes back into the shuffled deck.
        while top.kind=="+4" do self.deck[#self.deck+1]=top; self:shuffle(self.deck); top=self:one() end
        self.discard={top}; self.color=top.color
        self.turn=other(self.dealer); self.phase="turn"
        if top.kind=="SKIP" or top.kind=="REV" then self.turn=other(self.turn)
        elseif top.kind=="+2" then self:take(self.turn,2); self.turn=other(self.turn)
        elseif top.kind=="WILD" then self.phase="choose_start" end
        self:touch("Round "..self.round..". Match the color or symbol. First to 500 points wins.")
    end
    function g:chooseStart(p,color)
        if self.phase~="choose_start" or p~=self.turn or not validColor(color) then return false end
        self.color=color; self.phase="turn"; self:touch("Opening wild: color chosen."); return true
    end
    function g:play(p,index,color,announced)
        if not self:canPlay(p,index) then return false end
        local card=self.hands[p][index]
        if not card.color and not validColor(color) then return false end
        local illegal=card.kind=="+4" and self:hasColor(p,self.color,index)
        local oldColor=self.color
        self.risk=nil -- Starting the next play closes the previous UNO catch window.
        table.remove(self.hands[p],index)
        self.discard[#self.discard+1]=card
        self.color=card.color or color; self.drawn=nil; self.blocked=0
        if #self.hands[p]==1 and not announced then self.risk={player=p} end
        self.phase="turn"; self.turn=other(p)
        local message=(p==1 and "You played " or "Bot played ")..card.kind.."."
        if card.kind=="SKIP" or card.kind=="REV" then
            self.turn=p; message=message.." Two-player skip: play again!"
        elseif card.kind=="+2" then
            local n=self:take(other(p),2); self.turn=p
            message=message.." Opponent draws "..n.." and skips."
        elseif card.kind=="+4" then
            self.pending={offender=p,target=other(p),illegal=illegal,oldColor=oldColor}
            self.phase="challenge"
            message=message.." Opponent must accept or challenge."
        end
        if #self.hands[p]==1 then message=message..(announced and " UNO!" or " Forgot UNO...") end
        self.lastPlay={player=p,card=card}
        self:touch(message)
        if self.phase~="challenge" then self:finish() end
        return true
    end
    function g:resolve(p,challenge)
        local pending=self.pending
        if self.phase~="challenge" or not pending or pending.target~=p then return false end
        local message
        if challenge and pending.illegal then
            local n=self:take(pending.offender,4); self.turn=p
            message="Challenge won! The +4 player had the previous color and draws "..n.."."
        else
            local n=self:take(p,challenge and 6 or 4); self.turn=pending.offender
            message=challenge and "Challenge lost: +4 was legal. Draw "..n.." and skip." or "Accepted +4: draw "..n.." and skip."
        end
        self.pending=nil; self.phase="turn"; self.drawn=nil
        self:touch(message); self:finish(); return true
    end
    function g:draw(p)
        if self.turn~=p or self.phase~="turn" then return false end
        self.risk=nil
        local card=self:one()
        if card then
            self.hands[p][#self.hands[p]+1]=card
            self.blocked=0
            if self:matches(card) then self.phase="drawn"; self.drawn=card.id
            else self.turn=other(p) end
            self:touch((p==1 and "You drew" or "Bot drew").." one card."..(self.phase=="drawn" and " Play that card or pass." or " Turn passes."))
        else
            self.blocked=self.blocked+1; self.turn=other(p)
            if self.blocked>=2 then
                self.phase="round_over"
                self:touch("The deck is exhausted and both players are blocked. Round drawn; no points.")
            else self:touch("No cards available to draw. Turn passes.") end
        end
        return true
    end
    function g:pass(p)
        if self.phase~="drawn" or self.turn~=p then return false end
        self.drawn=nil; self.phase="turn"; self.turn=other(p); self:touch("Drawn card kept. Turn passes."); return true
    end
    function g:uno(p)
        if not self.risk or self.risk.player~=p or #self.hands[p]~=1 then return false end
        self.risk=nil; self:touch((p==1 and "You call" or "Bot calls").." UNO!"); return true
    end
    function g:catch(p)
        if not self.risk or self.risk.player==p then return false end
        local n=self:take(self.risk.player,2); self.risk=nil
        self:touch("Caught without UNO! Offender draws "..n.." cards."); return true
    end
    -- Only the bot's own hand, public opponent count, and a little randomness are used.
    function g:ai(p)
        if self.phase=="choose_start" and self.turn==p then return self:chooseStart(p,self:bestColor(p)) end
        if self.turn~=p then return false end
        if self.risk and self.risk.player~=p and random(100)<=75 then return self:catch(p) end
        if self.phase=="challenge" then
            return self:resolve(p,#self.hands[other(p)]>=4 and random(100)<=30)
        end
        if self.phase~="turn" and self.phase~="drawn" then return false end
        local best,weight=nil,-10000
        local counts={R=0,G=0,B=0,Y=0}
        for _,c in ipairs(self.hands[p]) do if c.color then counts[c.color]=counts[c.color]+1 end end
        for i,c in ipairs(self.hands[p]) do
            if self:canPlay(p,i) and (c.kind~="+4" or not self:hasColor(p,self.color,i)) then
                local value=c.color and counts[c.color]*3+(tonumber(c.kind) or (#self.hands[other(p)]<4 and 25 or 12)) or -20
                if c.kind=="+4" then value=-30 end
                if value>weight then best,weight=i,value end
            end
        end
        if best then return self:play(p,best,self:bestColor(p),random(100)>18) end
        if self.phase=="drawn" then return self:pass(p) end
        return self:draw(p)
    end
    g:newRound()
    return g
end

-- UNO VIEW: native entities only; no raw engine pointers or game/network mutations.
-- Keep the native command queue below its 128-command limit, even on a full redraw.
local commands,head,pendingSets={},1,{}
local function enqueue(method,id,props)
    if method=="Set" and pendingSets[id] then
        for k,v in pairs(props) do pendingSets[id].props[k]=v end
        return
    end
    pendingSets[id]=nil
    local command={method=method,id=id,props=props}
    commands[#commands+1]=command
    if method=="Set" then pendingSets[id]=command end
end
local function set(id,props) enqueue("Set",id,props) end
local function animate(id,props) enqueue("Animate",id,props) end
local function stop(id) enqueue("StopAnimation",id) end
local function create(kind,id,props) enqueue(kind,id,props) end
local function flush()
    local sent=0
    while head<=#commands and sent<44 do
        local command=commands[head]
        if not Proton[command.method](command.id,command.props) then break end
        if pendingSets[command.id]==command then pendingSets[command.id]=nil end
        head=head+1; sent=sent+1
    end
    if head>#commands then commands={}; head=1; pendingSets={} end
end
local function rgb(r,g,b,a) return b*16777216+g*65536+r*256+(a or 255) end
local themes={
    R={name="RED",item=4,color=rgb(179,56,70),word="LAVA"},
    G={name="GREEN",item=2,color=rgb(47,132,88),word="DIRT"},
    B={name="BLUE",item=6,color=rgb(45,102,177),word="DOOR"},
    Y={name="YELLOW",item=8,color=rgb(181,142,42),word="ROCK"},
    W={name="WILD",item=242,color=rgb(100,63,150),word="LOCK"}
}
local colorOrder={"R","G","B","Y"}
local screen=Client.GetScreen()
local W,H=math.min(980,screen.width-16),math.min(680,screen.height-16)
assert(W>=580 and H>=430,"UNO needs a game window at least 596 x 446 logical pixels")
local handH=math.floor(math.min(124,H*0.23))
local cardW=math.floor(math.min(90,(W-42)/8-7))
local handY=H-handH-92
local middleY=math.floor((128+handY-20-104)/2)
local discardX=math.floor(W/2+20)
local drawX=math.floor(W/2-145)
local spacing=cardW+7
local handX=math.floor((W-(spacing*8-7))/2)
local game=NewUno()
local page,armed,pendingWild,helpOpen=1,false,nil,false
local aiRevision,aiDue=-1,0
local lastRevision=-1
local flyUntil,drawUntil,confettiUntil=0,0,0
local paintedRound,paintedCounts=-1,{0,0}
local notice,noticeUntil="",0
local lastRoundPhase=""
local paint
local function now() return Script.GetTime() end
local function note(text) notice=text; noticeUntil=now()+1600; set("hint",{text=text}) end
local function theme(card) return themes[card and card.color or "W"] end
local function cardTitle(card) return (card.color and themes[card.color].name.." " or "")..card.kind end
local function group(id,visible) set(id,{visible=visible,recursive=true}) end
local function cardNodes(id,parent,x,y,w,h,clickable,visible)
    create("Panel",id,{parent=parent,x=x,y=y,width=w,height=h,color=themes.W.color,
        borderColor=rgb(180,205,220),clickable=clickable or false,visible=visible~=false})
    create("Text",id.."_rank",{parent=id,x=7,y=4,text="?",fontScale=math.min(0.86,w/115),visible=visible~=false})
    create("Item",id.."_item",{parent=id,x=(w-32)/2,y=math.max(27,(h-32)/2),itemID=2,
        frameType=-1,visible=visible~=false})
    create("Text",id.."_color",{parent=id,x=5,y=h-22,text="",fontScale=math.min(0.44,w/195),visible=visible~=false})
end
local function showCard(id,card,visible,alpha)
    local t=theme(card)
    set(id,{visible=visible,color=t.color,alpha=alpha or 1})
    set(id.."_rank",{visible=visible,text=card and ("`w"..card.kind) or "",alpha=alpha or 1})
    set(id.."_item",{visible=visible,itemID=t.item,alpha=alpha or 1})
    set(id.."_color",{visible=visible,text="`w"..t.name.." / "..t.word,alpha=alpha or 1})
end
local function button(id,parent,x,y,w,text,visible)
    create("Button",id,{parent=parent,x=x,y=y,width=w,height=33,text=text,
        fontScale=w<60 and 0.52 or math.min(0.52,w/190),visible=visible~=false})
end
local function party()
    confettiUntil=now()+1250
    for i=1,10 do
        local id="party_"..i
        stop(id)
        set(id,{visible=true,x=W/2,y=middleY+50,alpha=1,rotation=0})
        animate(id,{property="position",x=35+(i-1)*(W-70)/9,y=60+(i%3)*55,duration=1000,ease="easeOut"})
        animate(id,{property="rotation",rotation=i%2==0 and 260 or -260,duration=1000})
        animate(id,{property="alpha",alpha=0,delay=450,duration=650})
    end
end
local function flight(card,player,slot)
    showCard("flying",card,true,1)
    stop("flying")
    set("flying",{x=player==1 and (handX+(slot-1)*spacing) or W/2,y=player==1 and handY or 70,rotation=-8})
    animate("flying",{property="position",x=discardX,y=middleY,duration=360,ease="smooth"})
    animate("flying",{property="rotation",rotation=0,duration=360})
    flyUntil=now()+420
    set("discard",{alpha=0.45})
    animate("discard",{property="alpha",alpha=1,duration=450})
end
local function drawFlight(player,count)
    stop("draw_flying")
    set("draw_flying",{visible=true,x=drawX,y=middleY,color=rgb(47,72,111),rotation=0})
    set("draw_flying_rank",{visible=true,text="`w+"..count})
    set("draw_flying_item",{visible=false})
    set("draw_flying_color",{visible=true,text="`wGROW"})
    animate("draw_flying",{property="position",x=player==1 and W/2 or W/2-50,
        y=player==1 and handY or 70,duration=340,ease="smooth"})
    animate("draw_flying",{property="rotation",rotation=player==1 and 9 or -9,duration=340})
    drawUntil=now()+400
end
local function changed()
    armed=false
    paint()
end
local function playHuman(index,color)
    local card=game.hands[1][index]
    if not card or not game:canPlay(1,index) then note("`oMatch the active color or symbol; only the drawn card can be played after drawing."); return end
    local slot=(index-1)%8+1
    if game:play(1,index,color,armed) then
        pendingWild=nil
        flight(card,1,slot)
        changed()
    end
end

create("Panel","uno",{x=(screen.width-W)/2,y=(screen.height-H)/2,width=W,height=H,color=rgb(18,40,53,246)})
create("Text","title",{parent="uno",x=18,y=8,text="`wGROWTOPIA UNO",fontScale=0.86})
create("Text","scores",{parent="uno",x=W-265,y=13,text="",fontScale=0.53})
create("Text","opponent",{parent="uno",x=18,y=47,text="",fontScale=0.55})
create("Text","turn",{parent="uno",x=W-265,y=47,text="",fontScale=0.53})
for i=1,6 do
    create("Panel","back_"..i,{parent="uno",x=W/2-85+(i-1)*25,y=70,width=45,height=52,color=rgb(47,72,111)})
    create("Text","back_"..i.."_label",{parent="back_"..i,x=10,y=10,text="`w?",fontScale=0.8})
end
button("draw","uno",drawX,middleY,100,"DRAW +1")
create("Text","deck_count",{parent="uno",x=drawX,y=middleY+43,text="",fontScale=0.48})
create("Text","deck_help",{parent="uno",x=drawX,y=middleY+69,text="`oNo stacking",fontScale=0.43})
cardNodes("discard","uno",discardX,middleY,76,104,false)
create("Panel","active_color",{parent="uno",x=discardX+92,y=middleY+9,width=62,height=30,color=themes.R.color})
create("Text","active_name",{parent="uno",x=discardX+92,y=middleY+47,text="",fontScale=0.48})
create("Text","hand_title",{parent="uno",x=18,y=handY-28,text="",fontScale=0.58})
for i=1,8 do cardNodes("hand_"..i,"uno",handX+(i-1)*spacing,handY,cardW,handH,true,false) end
create("Text","hint",{parent="uno",x=18,y=H-80,text="",fontScale=0.47})
local controlW=math.floor((W-160)/5)
for i,info in ipairs({{"pass","PASS"},{"uno_call","UNO!"},{"catch","CATCH BOT"},{"next_round","NEXT ROUND"},{"help","RULES"}}) do
    button(info[1],"uno",18+(i-1)*(controlW+5),H-43,controlW,info[2])
end
button("prev","uno",W-113,H-43,42,"<")
button("next","uno",W-65,H-43,47,">")
cardNodes("flying","uno",discardX,middleY,76,104,false,false)
cardNodes("draw_flying","uno",drawX,middleY,66,88,false,false)

-- Popups start hidden on every descendant (native parenting only inherits position).
local popupW=math.min(450,W-40)
create("Panel","choose",{parent="uno",x=(W-popupW)/2,y=middleY-10,width=popupW,height=151,color=rgb(22,31,47,255),visible=false})
create("Text","choose_title",{parent="choose",x=12,y=10,text="`wChoose the next color",fontScale=0.7,visible=false})
local colorW=math.floor((popupW-30)/4)
for i,c in ipairs(colorOrder) do
    button("choose_"..c,"choose",10+(i-1)*(colorW+3),53,colorW,themes[c].name,false)
    set("choose_"..c,{color=themes[c].color})
end
button("cancel_color","choose",12,104,popupW-24,"CANCEL",false)
create("Panel","challenge",{parent="uno",x=(W-popupW)/2,y=middleY-10,width=popupW,height=157,color=rgb(40,28,50,255),visible=false})
create("Text","challenge_title",{parent="challenge",x=12,y=10,text="`wBot played a Wild +4!",fontScale=0.65,visible=false})
create("Text","challenge_hint",{parent="challenge",x=12,y=43,text="`oA failed challenge costs 6 cards.",fontScale=0.48,visible=false})
button("accept","challenge",12,82,(popupW-32)/2,"ACCEPT +4",false)
button("challenge_four","challenge",popupW/2+4,82,(popupW-32)/2,"CHALLENGE",false)
create("Text","challenge_note",{parent="challenge",x=12,y=126,text="`o+4 is illegal if its player held the old color.",fontScale=0.42,visible=false})

create("Panel","rules",{parent="uno",x=16,y=60,width=W-32,height=H-120,color=rgb(15,25,40,255),visible=false})
local ruleLines={
    "`wGROWTOPIA UNO / TWO PLAYERS",
    "`oMatch color or symbol. Wilds choose the next color.",
    "`oSkip and Reverse give you another turn. +2 draws two and skips.",
    "`oDraw once, then play ONLY that card or pass. No penalty stacking.",
    "`o+4: no matching color allowed. Bluffing risks a challenge!",
    "`oSuccessful challenge: offender draws 4. Failed challenge: draw 6.",
    "`oPress UNO before playing from 2 cards, or quickly after reaching 1.",
    "`oCatch the bot before its next play/draw if it forgets UNO (+2).",
    "`oNumbers score face value; actions 20; wilds 50. First to 500 wins.",
    "`oLava / Dirt / Door / Rock are the four colors. Lock cards are wild.",
    "`oThe bot uses local Lua rules and sees only its own cards.",
    "`oUse < and > for large hands. Stop the script to remove the game."
}
local ruleSpacing=math.min(27,(H-174)/#ruleLines)
for i,line in ipairs(ruleLines) do
    create("Text","rule_"..i,{parent="rules",x=12,y=10+(i-1)*ruleSpacing,text=line,fontScale=i==1 and 0.65 or math.min(0.48,(W-55)/1500),visible=false})
end
button("close_rules","rules",12,H-166,W-56,"BACK TO THE TABLE",false)
for i=1,10 do
    create("Text","party_"..i,{parent="uno",x=0,y=0,text=i%2==0 and "UNO!" or "+",
        fontScale=0.7,color=themes[colorOrder[(i-1)%4+1]].color,visible=false})
end

paint=function()
    if paintedRound==game.round then
        for p=1,2 do
            local gained=#game.hands[p]-paintedCounts[p]
            if gained>0 then drawFlight(p,gained) end
        end
    end
    paintedCounts={#game.hands[1],#game.hands[2]}; paintedRound=game.round
    page=math.max(1,math.min(page,math.max(1,math.ceil(#game.hands[1]/8))))
    local human=game.turn==1 and (game.phase=="turn" or game.phase=="drawn") and not pendingWild and not helpOpen
    set("scores",{text="`wYOU "..game.scores[1].." : "..game.scores[2].." BOT / 500"})
    set("opponent",{text="`wBOT: "..#game.hands[2].." cards   `oRound "..game.round})
    local phaseText=game.phase=="match_over" and "MATCH FINISHED" or game.phase=="round_over" and "ROUND FINISHED"
        or helpOpen and "READING RULES" or game.turn==1 and "YOUR TURN" or "BOT THINKING..."
    set("turn",{text="`w"..phaseText})
    for i=1,6 do group("back_"..i,i<=#game.hands[2]) end
    showCard("discard",game.discard[#game.discard],true)
    local active=themes[game.color or "W"]
    set("active_color",{color=active.color})
    set("active_name",{text="`w"..active.name})
    set("deck_count",{text="`wDeck: "..#game.deck})
    set("hand_title",{text="`wYOUR HAND: "..#game.hands[1].."   `oPage "..page.." / "..math.max(1,math.ceil(#game.hands[1]/8))})
    for i=1,8 do
        local index=(page-1)*8+i
        local c=game.hands[1][index]
        local legal=c and human and game:canPlay(1,index)
        showCard("hand_"..i,c,c~=nil,legal and 1 or 0.55)
        set("hand_"..i,{enabled=human and c~=nil,borderColor=legal and rgb(255,239,158) or rgb(80,100,115),
            x=handX+(i-1)*spacing,y=handY})
    end
    set("draw",{enabled=human and game.phase=="turn"})
    set("pass",{enabled=human and game.phase=="drawn"})
    set("uno_call",{text=armed and "UNO ARMED" or "UNO!",enabled=not helpOpen and
        ((human and #game.hands[1]==2) or (game.risk and game.risk.player==1))})
    set("catch",{enabled=not helpOpen and game.risk~=nil and game.risk.player==2})
    local over=game.phase=="round_over" or game.phase=="match_over"
    set("next_round",{text=game.phase=="match_over" and "NEW MATCH" or "NEXT ROUND",enabled=over and not helpOpen})
    set("prev",{enabled=page>1 and not helpOpen})
    set("next",{enabled=page*8<#game.hands[1] and not helpOpen})
    group("choose",not helpOpen and (pendingWild~=nil or (game.phase=="choose_start" and game.turn==1)))
    set("cancel_color",{enabled=pendingWild~=nil})
    group("challenge",not helpOpen and game.phase=="challenge" and game.turn==1)
    group("rules",helpOpen)
    if noticeUntil<=now() then set("hint",{text="`o"..game.message}) end
    if over and lastRoundPhase~=game.phase then party() end
    lastRoundPhase=game.phase
    lastRevision=game.revision
end

Script.On("OnProtonEvent","uno_controls",function(id,event)
    if event=="enter" and id:match("^hand_%d+$") then
        local i=tonumber(id:match("%d+"))
        local c=game.hands[1][(page-1)*8+i]
        if c and game.turn==1 and not pendingWild and not helpOpen then
            -- Animate the artwork without moving the hitbox out from under the mouse.
            animate(id.."_item",{property="scale",scaleX=1.13,scaleY=1.13,duration=100})
            note("`w"..cardTitle(c)..(c.kind=="+4" and game:hasColor(1,game.color) and " / RISKY BLUFF: you hold the active color!" or ""))
        end
        return
    elseif event=="leave" and id:match("^hand_%d+$") then
        animate(id.."_item",{property="scale",scaleX=1,scaleY=1,duration=100})
        return
    end
    if event~="click" then return end
    if id=="help" or id=="close_rules" then helpOpen=not helpOpen; paint(); return end
    if helpOpen then return end
    if id:match("^choose_[RGBY]$") then
        local color=id:sub(-1)
        if game.phase=="choose_start" and game.turn==1 then game:chooseStart(1,color); changed()
        elseif pendingWild then
            for i,c in ipairs(game.hands[1]) do if c.id==pendingWild then playHuman(i,color); break end end
        end
        return
    end
    if id=="cancel_color" then pendingWild=nil; paint(); return end
    if pendingWild then return end
    -- Ignore card/page/draw clicks while their previous visual state is still queued.
    -- UNO and catch remain available during animations so their timing window is fair.
    if (id:match("^hand_%d+$") or id=="draw" or id=="pass" or id=="prev" or id=="next") and
        (head<=#commands or now()<flyUntil or now()<drawUntil) then return end
    if id=="prev" then page=math.max(1,page-1); paint()
    elseif id=="next" then page=math.min(math.max(1,math.ceil(#game.hands[1]/8)),page+1); paint()
    elseif id=="draw" then if game:draw(1) then changed() end
    elseif id=="pass" then if game:pass(1) then changed() end
    elseif id=="uno_call" then
        if game:uno(1) then changed()
        elseif game.turn==1 and #game.hands[1]==2 then armed=not armed; paint() end
    elseif id=="catch" then if game:catch(1) then paint() end
    elseif id=="accept" or id=="challenge_four" then
        if game:resolve(1,id=="challenge_four") then changed() end
    elseif id=="next_round" and (game.phase=="round_over" or game.phase=="match_over") then
        if game.phase=="match_over" then game=NewUno(); paintedRound=-1 else game:newRound() end
        page=1; pendingWild=nil; changed()
    elseif id:match("^hand_%d+$") then
        local index=(page-1)*8+tonumber(id:match("%d+"))
        local c=game.hands[1][index]
        if not c or not game:canPlay(1,index) then note("`oThat card cannot be played right now.")
        elseif not c.color then pendingWild=c.id; paint()
        else playHuman(index) end
    end
end)
Script.On("OnProtonResult","uno_errors",function(id,operation,success,reason)
    if success==0 then Log("UNO: "..id.." / "..operation..": "..reason) end
end)
Script.Every(30,function()
    local time=now()
    if not helpOpen and not pendingWild and game.turn==2 and
        (game.phase=="turn" or game.phase=="drawn" or game.phase=="choose_start" or game.phase=="challenge") then
        if aiRevision~=game.revision then aiRevision=game.revision; aiDue=time+1100 end
        if time>=aiDue then
            local old=game.lastPlay
            game:ai(2)
            if game.lastPlay~=old and game.lastPlay.player==2 then flight(game.lastPlay.card,2,1) end
            paint()
            aiRevision=-1
        end
    else aiRevision=-1 end
    if lastRevision~=game.revision then paint() end
    if flyUntil>0 and time>=flyUntil then group("flying",false); flyUntil=0 end
    if drawUntil>0 and time>=drawUntil then group("draw_flying",false); drawUntil=0 end
    if confettiUntil>0 and time>=confettiUntil then
        for i=1,10 do set("party_"..i,{visible=false}) end
        confettiUntil=0
    end
    if noticeUntil>0 and time>=noticeUntil then noticeUntil=0; set("hint",{text="`o"..game.message}) end
    flush()
end)
paint()
Sleep(-1)
