-- A creature that comes for Link. What it's like is in its values (workshop/creatures/sheet.py).
local v = me.values
local pace = v.pace or 40 -- how fast its walk carries it, played as it was made
local speed, reach, wide = v.speed or 60, v.reach or 60, v.wide or 50
local angry, open = not v.calm, false -- calm: it lets Link look at it until he strikes it

local function flat(p)
	return vector.create(p.x, 0, p.z)
end

local function far(a, b)
	return vector.magnitude(flat(a - b))
end

local function cry(name)
	if v[name] then
		me:sound(v[name])
	end
end

-- Whether it stands still because he's looking at it.
local function watched()
	return v.shy and me:seen()
end

-- One update's way there. Gives back how far it still is.
local function step(there, fast)
	me:play("walk", math.clamp(fast / pace, 0.6, 2.5))
	return me:step_to(there, fast, v.turns)
end

local function blow()
	cry("voice")
	me:guard(false)
	me:begin("raise", v.quick)
	for _ = 1, math.ceil((v.raise or 0.8) / (v.quick or 1) * 20) do
		me:step_to(link:pos(), 0, 120) -- it follows him while it lifts, but not once it strikes
		wait()
	end
	me:begin("blow", v.quick)
	cry("strikes")
	if v.shakes then
		world.shake(v.shakes, 0.4)
	end
	local landed
	if v.lunge then
		-- What it does is found out as it flies.
		local ahead = flat(link:pos() - me:pos())
		local there = me:pos() + ahead / math.max(vector.magnitude(ahead), 1) * v.lunge
		for _ = 1, 6 do
			me:step_to(there, v.lunge / 0.3, 0)
			wait()
		end
	end
	landed = me:strike(reach, wide, v.lunge and 0.1 or 0.25, nil, v.how)
	if landed == "hit" then
		cry("pleased")
	end
	open = true
	wait(landed == "blocked" and (v.rest or 1) * 1.6 or (v.rest or 1))
	open = false
	me:guard(v.guards == true)
end

local function wander()
	local turn = math.random() * 2 * math.pi
	local there = me:home() + vector.create(math.sin(turn), 0, math.cos(turn)) * math.random() * (v.roams or 60)
	for _ = 1, 100 do
		if (angry and me:near_link(v.sees or 350)) or step(there, math.min(speed, pace)) < 2 then
			break
		end
		wait()
	end
	me:play("idle")
	for _ = 1, math.random(20, 70) do
		if angry and me:near_link(v.sees or 350) then
			return
		end
		wait()
	end
end

function on_start(me)
	me:guard(v.guards == true)
	if v.wakes and angry then
		-- Nobody notices it until he's beside it.
		me:lie_low(true)
		me:play("idle", 0)
		wait_until(function() return me:near_link(v.wakes) end)
		me:lie_low(false)
		cry("voice")
		me:play("idle")
		wait(0.5)
	end
	local lost = 0
	while true do
		local d = me:link_distance()
		if not angry then
			if v.roams then
				wander()
			else
				me:play("idle")
				wait(0.2)
			end
		elseif watched() then
			me:play("walk", 0)
			wait()
		elseif d < reach * 0.8 + (v.lunge or 0) then
			blow()
		elseif d < (v.sees or 350) * (lost < 60 and 1.4 or 1) and far(link:pos(), me:home()) < (v.leash or 900) then
			-- What it can't see it goes on looking for a while.
			lost = me:sees_link() and 0 or lost + 1
			step(link:pos(), if d > reach * 3 then speed * (v.haste or 1) else speed)
			if v.steps and math.random(12) == 1 then
				me:sound(v.steps)
			end
			wait()
		elseif far(me:pos(), me:home()) > (v.roams or 60) + 20 then
			step(me:home(), math.min(speed, pace * 1.5))
			wait()
		else
			wander()
		end
	end
end

function on_hit(me, by, cost)
	if not angry then
		angry = true
		cry("voice")
	end
	if cost == 0 then
		if v.guards and not open then
			me:sound("NA_SE_IT_SHIELD_REFLECT_SW")
		end
		return
	end
	cry("hurt")
	for i = 1, 4 do
		me:tilt(i % 2 == 0 and 0 or -6, i % 2 == 0 and 3 or -3)
		wait()
	end
	me:tilt(0, 0)
end

function on_beaten(me)
	cry("dies")
	me:begin("raise", 0.6)
	for i = 1, 14 do -- it shivers, and goes over backwards
		me:tilt(-i * i * 0.4, math.random(-4, 4))
		wait()
	end
	me:effect("dust", me:pos(), v.size or 1)
	wait(0.3)
end
