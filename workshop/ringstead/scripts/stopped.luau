-- The deaf one. No tune gets him up and none lays him down: he walks up and down where he was put, his head hanging, one leg hauled after
-- the other. He hears nothing, so somebody behind him has him for nothing; but he sees.
-- From a little way off he throws himself at Link, all his length, and then he's lying there and has to get up again: that's the moment.
-- Near by the long arm comes round, from his right to his left. A shield stops either, and so does a stone in the face: it throws him back.
local v = me.values
local busy, struck, down, felt = false, nil, false, false
local function flat(p) return vector.create(p.x, 0, p.z) end
-- How many degrees Link is off from where he looks.
local function off(me)
	local d = flat(link:pos() - me:pos())
	local a = math.deg(math.atan2(d.x, -d.z)) - me:facing()
	return math.abs((a + 180) % 360 - 180)
end
local function notices(me)
	local d = me:link_distance()
	return d < 60 or d < (v.sees or 180) and off(me) < 75 and me:sees_link()
end
-- For so many updates, unless something throws him out of it: `each` runs in every one.
local function through(updates, each)
	for i = 1, updates do
		if struck then return false end
		if each then each(i) end
		wait()
	end
	return not struck
end
local function reels(me)
	struck = nil
	me:sound("NA_SE_EN_REDEAD_DAMAGE")
	me:begin("reel")
	for i = 1, 23 do
		if i < 8 then me:step_to(me:pos() * 2 - link:pos(), 0, 0) end
		wait()
	end
	struck = nil
end
local function lunges(me)
	me:begin("wind")
	me:sound("NA_SE_EN_REDEAD_AIM")
	-- He turns with Link until he's all the way back, and no further: step aside then.
	if not through(17, function(i) me:step_to(link:pos(), 0, i < 12 and 150 or 0) end) then return reels(me) end
	me:sound("NA_SE_EN_REDEAD_ATTACK")
	me:begin("lunge")
	busy = true
	local f = math.rad(me:facing())
	local way = vector.create(math.sin(f), 0, -math.cos(f))
	local far = math.clamp(me:link_distance() - 26, 34, 84)
	local i, stopped = 0, false
	local function flies()
		i += 1
		if i >= 2 and i <= 11 and not stopped then me:step_to(me:pos() + way * 400, far * 2, 0) end
		if i == 11 then
			down = true
			me:body(0, 26)
			me:sound("NA_SE_EN_REDEAD_DEAD")
			me:effect("dust", me:pos() + way * 16, 0.8)
			world.shake(2, 0.2)
		end
	end
	for _ = 1, 3 do
		flies()
		wait()
	end
	stopped = me:strike(46, 42, 0.4, v.hurts, "knock", flies) == "blocked"
	while i < 24 do
		flies()
		wait()
	end
	me:play("down")
	wait(1.1)
	me:begin("getup")
	me:sound("NA_SE_EN_REDEAD_CRY")
	wait(0.9)
	down = false
	me:body(0, 60)
	wait(0.75)
	busy, struck = false, nil
end
local function swings(me)
	me:begin("draw")
	me:sound("NA_SE_EN_REDEAD_AIM")
	if not through(15, function(i) me:step_to(link:pos(), 0, i < 11 and 120 or 0) end) then return reels(me) end
	me:begin("swipe")
	me:sound("NA_SE_EN_REDEAD_ATTACK")
	wait(0.1)
	busy = true
	local met = me:strike(60, 72, 0.25, v.hurts)
	busy = false
	if met == "blocked" then return reels(me) end
	through(18)
	if struck then reels(me) end
end
local function hunts(me)
	me:begin("notice")
	me:sound("NA_SE_EN_REDEAD_CRY")
	if not through(26, function(i) if i > 8 then me:step_to(link:pos(), 0, 90) end end) then reels(me) end
	local home, cool, t = me:home(), 6, 0
	while vector.magnitude(flat(link:pos() - home)) < (v.leash or 300) do
		local d = me:link_distance()
		cool -= 1
		if struck then
			reels(me)
			cool = 8
		elseif cool <= 0 and d < 58 and off(me) < 50 then
			swings(me)
			cool = math.random(10, 22)
		elseif cool <= 0 and d > 66 and d < 112 and off(me) < 16 and me:sees_link() then
			lunges(me)
			cool = math.random(20, 36)
		else
			-- His feet go as fast as he does: 33 a second is `walk` as it was made.
			local v_ = d > 50 and 38 or 0
			if v_ > 0 then me:play("walk", v_ / 33) else me:play("idle") end
			me:step_to(link:pos(), v_, 95)
			t += 1
			if t % 70 == 0 then me:sound("NA_SE_EN_REDEAD_CRY") end
			wait()
		end
	end
end
function on_start(me)
	local home, t = me:home(), math.random(0, 60)
	local f = math.rad(me:facing())
	local side = vector.create(math.cos(f), 0, math.sin(f)) * 46
	while true do
		if struck then reels(me) end
		if notices(me) or felt then
			felt = false
			hunts(me)
		else
			-- up and down, a few steps each way, and a while in between
			t += 1
			local to = home + side * (t % 400 < 200 and 1 or -1)
			if me:step_to(to, 0, 60) > 6 then
				me:play("pace")
				me:step_to(to, 20, 0)
			else
				me:play("idle")
			end
			wait()
		end
	end
end
function on_hit(me, by, cost)
	if cost > 0 then me:sound("NA_SE_EN_REDEAD_DAMAGE") end
	-- Cuts don't stop him: there's nobody in there to mind. A stone in the face does, unless he's let himself go already.
	felt = true
	if by ~= "sword" and not busy then struck = by end
end
function on_beaten(me)
	me:sound("NA_SE_EN_REDEAD_DEAD")
	me:play_once(down and "ends" or "die")
	wait(0.3)
end
