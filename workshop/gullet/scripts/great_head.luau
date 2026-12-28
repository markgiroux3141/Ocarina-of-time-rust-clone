-- it looks at whoever goes past, down at first and then up
function on_start(me)
	local v, tilt, yaw = me.values, 0, 0
	while true do
		local d = link:pos() + vector.create(0, 45, 0) - me:pos()
		local to = math.clamp(math.deg(math.atan2(-d.y, 150 + math.abs(d.z))), -46, 24)
		if link:pos().z < me:pos().z - 700 then to = 10 end
		tilt += math.clamp(to - tilt, -1.1, 1.1)
		me:tilt(tilt, 0)
		-- the jaw reads it from here
		world.set("great_tilt", math.floor(tilt * 10 + 0.5))
		wait()
	end
end
