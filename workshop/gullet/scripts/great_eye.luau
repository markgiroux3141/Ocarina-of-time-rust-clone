-- the floor of the shaft
function on_start(me)
	local jump, still = 0, 0
	while true do
		local d = link:pos() - me:pos()
		if d.z < -400 then
			wait(0.5)
		else
			local flat = math.sqrt(d.x * d.x + d.z * d.z)
			if math.random() < 0.02 then jump = math.random(-5, 5) end
			if math.random() < 0.15 then jump = 0 end
			me:face(math.deg(math.atan2(d.x, -d.z)) + jump)
			me:tilt(-math.deg(math.atan2(d.y, flat)), 0)
			wait()
		end
	end
end
