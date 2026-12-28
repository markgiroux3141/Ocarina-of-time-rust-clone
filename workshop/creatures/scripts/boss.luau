-- A boss: it wakes when Link comes near, and can only be hurt for a while after its blow. The blow is one of two:
-- close by it falls on him; from further off what it strikes runs along the floor to where he stood.
local v = me.values
local pace, speed, reach, wide = v.pace or 40, v.speed or 40, v.reach or 160, v.wide or 160
local woken = false

local function flat(p)
	return vector.create(p.x, 0, p.z)
end

local function cry(name)
	if v[name] then
		me:sound(v[name])
	end
end

-- Less than half its health left.
local function furious()
	return me:health() * 2 < (v.health or 24)
end

local function wave()
	local from, d = me:pos(), flat(link:pos() - me:pos())
	local way = d / math.max(vector.magnitude(d), 1)
	local hurt = false
	for i = 1, math.floor((v.far or 620) / 34) do
		local at = from + way * (reach * 0.6 + i * 34)
		me:effect(v.wave or "dust", at, 1.4)
		if i % 4 == 1 then
			me:sound(v.runs or "NA_SE_EV_STONE_BOUND")
		end
		local off = link:pos() - at
		if not hurt and vector.magnitude(flat(off)) < 38 and math.abs(off.y) < 24 then
			hurt = true
			link:hurt((v.hurts or 1) * 0.5)
		end
		wait()
	end
end

local function blow(near)
	local quick = furious() and 1.35 or 1
	cry("voice")
	me:begin("raise", quick)
	for _ = 1, math.ceil((v.raise or 1) / quick * 20) do
		me:step_to(link:pos(), 0, 70)
		wait()
	end
	cry("strikes")
	me:begin("blow", quick)
	world.shake(6, 0.5)
	me:guard(false)
	if near then
		me:effect("dust", me:pos() + flat(link:pos() - me:pos()) * 0.6, 2)
		if me:strike(reach, wide, 0.3, nil, "knock") == "hit" then
			cry("pleased")
		end
	else
		wave()
	end
	me:play("idle", 0.5) -- out of breath: now
	wait((v.rest or 2) / (furious() and 1.3 or 1))
	me:guard(true)
end

function on_start(me)
	me:guard(true)
	me:play("idle", 0.4)
	wait_until(function() return woken or (not v.calm and me:near_link(v.wakes or 380)) end)
	woken = true
	local at = me:pos() + vector.create(0, (v.high or 150) * 0.6, 0)
	local d = flat(link:pos() - me:pos())
	local way = d / math.max(vector.magnitude(d), 1)
	cry("voice")
	if not v.calm then
		world.watch(at + way * (v.high or 150) * 1.7 + vector.create(0, -20, 0), at, 2.6)
	end
	world.shake(4, 2)
	me:play_once("raise", 0.5)
	me:play("idle")
	local since = 0
	while true do
		local d = me:link_distance()
		since += 1
		if d < reach * 0.9 then
			blow(true)
			since = 0
		elseif since > (furious() and 40 or 80) and me:sees_link() then
			blow(false)
			since = 0
		elseif not v.stays and (vector.magnitude(flat(me:pos() - me:home())) < (v.leash or 400) or vector.magnitude(flat(link:pos() - me:home())) < (v.leash or 400)) then
			me:play("walk", math.clamp(speed / pace, 0.6, 2.5))
			me:step_to(link:pos(), speed, 60)
			wait()
		else
			me:play("idle")
			me:step_to(link:pos(), 0, 60)
			wait()
		end
	end
end

function on_hit(me, by, cost)
	woken = true
	if cost == 0 then
		me:sound("NA_SE_IT_SHIELD_REFLECT_SW")
		wait(0.3)
		return
	end
	cry("hurt")
	for i = 1, 4 do
		me:tilt(i % 2 == 0 and 0 or -4, i % 2 == 0 and 2 or -2)
		wait()
	end
	me:tilt(0, 0)
end

function on_beaten(me)
	cry("dies")
	world.shake(5, 3)
	me:begin("raise", 0.3)
	local high, wide = v.high or 150, (v.wide or 160) * 0.5
	for i = 1, 40 do
		me:effect("fire", me:pos() + vector.create(math.random(-wide, wide), math.random(10, high), math.random(-wide, wide)), 2)
		me:tilt(math.random(-3, 3), math.random(-3, 3))
		wait()
	end
	for i = 1, 12 do
		me:tilt(-i * i * 0.5, 0)
		wait()
	end
	me:effect("dust", me:pos(), 4)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
