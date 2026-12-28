-- a doll. Its head follows, but only while nobody looks
local function seen(me)
	local d = me:pos() - link:pos()
	local want = math.deg(math.atan2(d.x, -d.z))
	return math.abs((want - link:facing() + 540) % 360 - 180) < 62
end
function on_start(me)
	wait(1 + me.values.late)
	while true do
		wait(0.3)
		if me:link_distance() < 700 and not seen(me) then
			me:face(link:pos())
			if math.random() < 0.08 then me:tilt(0, math.random(-14, 14)) end
		end
	end
end
