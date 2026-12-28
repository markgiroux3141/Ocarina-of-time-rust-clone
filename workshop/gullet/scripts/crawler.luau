-- it comes down the corridor on its hands. `count`: 0 not yet, 1 it's coming, 2 it's stuck in the last door
function on_start(me)
	local v = me.values
	local z, step = v.low - 170, 0
	me:show(false)
	wait_until(function() return link:pos().z > v.when and link:pos().z < v.last end)
	local l = link:pos()
	me:sound("NA_SE_EN_MGANON_ROAR")
	world.shake(6, 1.5)
	wait(1.1)
	if link:pos().z > v.last then return end
	l = link:pos()
	me:show(true)
	me:set("count", 1)
	world.watch(vector.create(34, 84, l.z + 150), vector.create(-6, 96, l.z - 300), 3.4)
	me:effect("dust", vector.create(60, 60, v.low + 10), 3)
	me:effect("dust", vector.create(-60, 90, v.low + 10), 3)
	local seen = 68
	while z < v.last do
		local d = link:pos().z - z
		local fast = math.clamp(70 + (d - 150) * 0.62, 88, 285)
		if seen > 0 then
			seen -= 1
			fast = 62
		end
		step += 0.05 * fast / 62
		z = math.min(z + fast * (1 + 0.55 * math.sin(step * 2)) * 0.05, v.last)
		me:put(vector.create(math.sin(step) * 5, math.abs(math.sin(step)) * 5, z))
		me:tilt(math.sin(step * 2) * 4, math.sin(step) * 5)
		if math.sin(step * 2) > 0.97 then
			me:sound("NA_SE_EN_DODO_J_WALK")
			if d < 700 then world.shake(3, 0.15) end
		end
		if math.random() < 0.012 then me:sound("NA_SE_EN_MGANON_BREATH") end
		if seen <= 0 and d < 178 and d > -120 then
			me:sound("NA_SE_EN_DEADHAND_BITE")
			link:hurt(1.5)
			world.shake(7, 0.4)
			for i = 1, 22 do
				me:tilt(math.sin(i * 1.3) * 7, 0)
				wait()
			end
		end
		wait()
	end
	-- too large for the door
	me:set("count", 2)
	me:sound("NA_SE_EV_STONE_BOUND")
	world.shake(9, 0.9)
	wait(0.4)
	me:sound("NA_SE_EN_MGANON_ROAR")
	local t = 0
	while true do
		t += 1
		local k = math.max(math.sin(t * 0.16), 0)
		me:put(vector.create(math.sin(t * 0.7) * 3 * k, 0, v.last - 26 + 26 * k))
		me:tilt(math.sin(t * 0.9) * 5 * k, math.sin(t * 0.37) * 6)
		if t % 40 == 12 and me:link_distance() < 900 then
			me:sound("NA_SE_EV_STONE_BOUND")
			if me:link_distance() < 500 then world.shake(3, 0.2) end
		end
		local d = link:pos().z - v.last
		if d < 172 and d > -100 and t % 20 == 0 then link:hurt(1) end
		wait()
	end
end
