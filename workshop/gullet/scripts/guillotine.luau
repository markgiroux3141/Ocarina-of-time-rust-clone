-- a blade between two posts: a rattle, it falls, it's hauled up again
function on_start(me)
	local home, v = me:home(), me.values
	local function at(by) me:put(home - vector.create(0, by, 0)) end
	local function hurts()
		local d = link:pos() - me:pos()
		if math.abs(d.z) < 26 and math.abs(d.x) < v.half + 10 and d.y > -70 and d.y < 40 then link:hurt(1) end
	end
	wait(v.late)
	while true do
		if me:link_distance() > 1500 then
			wait(0.5)
		else
			wait(v.rests - 0.6)
			me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK")
			for i = 1, 12 do
				at(6 + (i % 2) * 3)
				wait()
			end
			local by, fast = 6, 0
			me:sound("NA_SE_IT_SWORD_SWING_HARD")
			while by < v.falls do
				fast += 14
				by = math.min(by + fast, v.falls)
				at(by)
				hurts()
				wait()
			end
			me:sound("NA_SE_EV_METALDOOR_CLOSE")
			if me:link_distance() < 700 then world.shake(4, 0.3) end
			for i = 1, 10 do
				hurts()
				wait()
			end
			while by > 0 do
				by = math.max(by - 7, 0)
				if by % 35 < 7 then me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK_B") end
				at(by)
				wait()
			end
		end
	end
end
