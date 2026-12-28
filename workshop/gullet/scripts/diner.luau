-- a guest's head. It looks at what's on the table, and Link is on the table
function on_start(me)
	local v, at, still = me.values, 0, true
	local t = v.late * 7
	wait(v.late)
	while true do
		local d = link:pos() - me:pos()
		if math.abs(d.z) > 900 then
			wait(0.5)
		else
			local to = (math.deg(math.atan2(d.x, -d.z)) - v.base + 540) % 360 - 180
			to = math.clamp(to, -v.most, v.most)
			if math.abs(to - at) > 9 and still then
				still = false
				if math.abs(d.z) < 350 and math.random() < 0.4 then me:sound("NA_SE_EV_STONE_BOUND") end
			elseif math.abs(to - at) < 2 then
				still = true
			end
			if not still then at += math.clamp(to - at, -v.fast, v.fast) end
			t += 0.05
			me:face(at)
			me:tilt(math.sin(t * 1.1) * 1.5, math.sin(t * 0.7 + v.late * 9) * 2)
			wait()
		end
	end
end
