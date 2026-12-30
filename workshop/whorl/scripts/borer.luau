-- the one that drills. It comes up out of the floor of the heart. Its shell turns every blade and every seed; but it runs straight, and
-- a pillar holds it fast by the point for a while, with its soft end out, and a shield dazes it. `p1x`, `p1z` and so on: where the pillars stand
local v = me.values
local soft, stuck = false, false
local pillars = {}
local function flat(p) return vector.create(p.x, 0, p.z) end
local function far(a, b) return vector.magnitude(flat(a - b)) end
local function dirt(me, big)
	me:effect("dust", me:pos() - vector.create(math.sin(math.rad(me:facing())) * -30, 0, math.cos(math.rad(me:facing())) * 30), big or 0.9)
end
-- it ran into a shield: its drill stands still, and it doesn't turn after Link. There's time to walk round to its side: from
-- before, the shell is still in the way
local function dazed(me, way)
	me:sound("NA_SE_EN_DODO_M_DOWN")
	me:play("dazed")
	local n = math.floor((v.dazed or 3.6) * 20)
	for i = 1, n do
		if i <= 8 then
			me:step_to(me:pos() - way * 60, 110 - 12 * i, 0)
			me:tilt(-10 * math.sin(i / 8 * math.pi), 0)
		elseif i == n - 9 then
			-- it comes to itself: the drill starts again
			me:sound("NA_SE_EN_DODO_M_CRY")
			me:play("idle", 2)
		end
		local d = flat(link:pos() - me:pos())
		local before = vector.dot(d, way) > 0.6 * vector.magnitude(d)
		soft = not before
		me:guard(before)
		wait()
	end
	soft = false
	me:guard(true)
end
function on_start(me)
	for i = 1, 6 do
		if v["p" .. i .. "x"] then table.insert(pillars, vector.create(v["p" .. i .. "x"], 0, v["p" .. i .. "z"])) end
	end
	local home = me:home()
	me:guard(true)
	me:lie_low(true)
	me:show(false)
	-- the room is wider on one side: `wx`, `wz` is the middle of that
	local wide = v.wx and vector.create(v.wx, 0, v.wz) or home
	wait_until(function()
		local p = link:pos()
		return (far(p, home) < (v.wakes or 240) or far(p, wide) < 250) and math.abs(p.y - home.y - 6) < 10
	end)
	me:set("on", true)
	-- it's heard before it's seen
	world.watch(home + vector.create(v.cx, 120, v.cz), home + vector.create(0, 24, 0), 3.4)
	for i = 1, 26 do
		me:hum("NA_SE_EN_DODO_M_GND")
		if i % 4 == 0 then me:effect("dust", home + vector.create(math.random(-24, 24), 0, math.random(-24, 24)), 1 + i / 20) end
		if i == 10 then world.shake(3, 2) end
		wait()
	end
	me:show(true)
	me:sound("NA_SE_EN_DODO_M_UP")
	world.music("mini_boss")
	me:play("charge")
	for i = 1, 20 do
		local k = i / 20
		me:put(home - vector.create(0, 84 * (1 - k * k * (3 - 2 * k)), 0))
		me:tilt(-86 * (1 - k * k), 0)
		if i % 3 == 0 then me:effect("dust", home, 1.6) end
		wait()
	end
	me:put(home)
	me:tilt(0, 0)
	me:play("idle")
	me:lie_low(false)
	wait(0.8)
	while true do
		-- it gets its breath, and turns after him
		me:play("walk")
		for i = 1, math.random(16, 34) do
			me:step_to(link:pos(), me:link_distance() > 190 and 46 or 0, 150)
			wait()
		end
		me:begin("raise")
		me:sound("NA_SE_EN_DODO_M_CRY")
		for i = 1, 15 do
			me:step_to(link:pos(), 0, 130)
			wait()
		end
		me:play("charge")
		local d = flat(link:pos() - me:pos())
		local way = d / math.max(vector.magnitude(d), 1)
		local speed, held, turned, last = 5, false, false, me:pos()
		for i = 1, 60 do
			speed = math.min(speed + 1.2, (v.speed or 290) / 20)
			me:hum("NA_SE_EN_DODO_M_GND")
			if i % 2 == 0 then dirt(me) end
			me:step_to(me:pos() + way * 200, speed * 20, 0)
			local went = me:strike(60, 56, 0.05, v.hurts or 0.5, "knock")
			if went == "hit" then
				me:sound("NA_SE_EN_DODO_M_EAT")
			elseif went == "blocked" then
				-- that's the end of this one: the shield is knocked aside by it, so another stab would find him
				turned = true
				break
			end
			local p = me:pos()
			for _, c in pillars do
				local ahead = p + way * 52
				if far(ahead, c) < 44 or far(p, c) < 60 then
					held = true
				end
			end
			-- stopped short: by a pillar it struck with its shoulder, or by the wall
			if not held and i > 4 and far(p, last) < speed * 0.4 then
				for _, c in pillars do
					if far(p + way * 30, c) < 92 then
						held = true
						way = flat(c - p) / math.max(far(c, p), 1)
						for _ = 1, 4 do
							me:step_to(c, 0, 400)
							wait()
						end
					end
				end
				break
			end
			if held then break end
			last = p
		end
		world.shake(held and 5 or 3, 0.4)
		me:sound("NA_SE_EV_STONE_BOUND")
		me:effect("dust", me:pos() + way * 60, 1.8)
		if held then
			-- fast by its point
			stuck, soft = true, true
			me:guard(false)
			me:sound("NA_SE_EN_DODO_M_DOWN")
			me:play("stuck")
			for i = 1, math.floor((v.held or 3.1) * 20) do
				if i % 9 == 0 then me:effect("dust", me:pos() + way * 58, 0.6) end
				wait()
			end
			stuck, soft = false, false
			me:guard(true)
			me:begin("raise", 1.6)
			for i = 1, 10 do
				me:step_to(me:pos() - way * 60, 90, 0)
				wait()
			end
		elseif turned then
			dazed(me, way)
		else
			me:play("idle")
			for i = 1, 12 do
				me:step_to(me:pos() - way * 60, 50, 0)
				wait()
			end
		end
	end
end
function on_hit(me, by, cost)
	if cost == 0 then
		if not soft then me:sound("NA_SE_IT_SHIELD_REFLECT_SW") end
		return
	end
	me:sound("NA_SE_EN_DODO_M_MOVE")
end
function on_beaten(me)
	me:sound("NA_SE_EN_DODO_M_DEAD")
	me:play("stuck", 2)
	world.shake(4, 1.4)
	for i = 1, 26 do
		me:tilt(0, i * i * 0.27)
		if i % 4 == 0 then me:effect("dust", me:pos(), 1.8) end
		wait()
	end
	world.music()
end
