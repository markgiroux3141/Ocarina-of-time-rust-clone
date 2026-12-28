-- comes up out of the bath behind you, and goes down again as you turn
function on_start(me)
	local home, up = me:home(), 0
	while true do
		local d = me:pos() - link:pos()
		local flat = vector.magnitude(vector.create(d.x, 0, d.z))
		local want = math.deg(math.atan2(d.x, -d.z))
		local seen = math.abs((want - link:facing() + 540) % 360 - 180) < 70
		if flat > 600 then
			up = 0
		elseif seen and flat < 330 then
			up = math.max(0, up - (up > 0.9 and 0.02 or 0.05))
		else
			if up == 0 then me:sound("NA_SE_EV_WATER_BUBBLE") end
			up = math.min(1, up + 0.02)
		end
		me:put(home + vector.create(0, me.values.up * up, 0))
		me:show(up > 0.02)
		if up < 0.5 then me:face(link:pos()) end
		wait()
	end
end
