-- a blade on a long arm
function on_start(me)
	local v = me.values
	local t = v.late
	local home, was = me:home(), 0
	while true do
		if me:link_distance() > 1600 then
			wait(0.5)
		else
			t += 0.05
			local a = math.sin(t / v.every * 2 * math.pi) * math.rad(v.wide)
			me:tilt(0, math.deg(a))
			local d = link:pos() - (home + vector.create(-math.sin(a) * v.long, -math.cos(a) * v.long, 0))
			if math.abs(d.z) < 24 and math.abs(d.x) < 78 and d.y > -80 and d.y < 110 then link:hurt(1) end
			if (was < 0) ~= (a < 0) and me:link_distance() < 800 then me:sound("NA_SE_IT_SWORD_SWING_HARD") end
			was = a
			wait()
		end
	end
end
