-- never looks at anything else
function on_start(me)
	local jump, below = 0, me.values and me.values.below
	while true do
		local d = link:pos() + vector.create(0, 45, 0) - me:pos()
		-- the one in the water looks at Link in the water
		if below then d = vector.create(d.x, below - link:pos().y - 45 - me:pos().y, d.z) end
		if math.abs(d.z) > 1300 then
			wait(1)
		else
			local flat = math.sqrt(d.x * d.x + d.z * d.z)
			if math.random() < 0.03 then jump = math.random(-6, 6) end
			me:face(math.deg(math.atan2(d.x, -d.z)) + jump)
			me:tilt(math.deg(math.atan2(-d.y, flat)), 0)
			if math.random() < 0.2 then jump = 0 end
			wait()
		end
	end
end
