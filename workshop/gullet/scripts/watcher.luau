-- stands with its face to the wall. Look away, and it's looking at you
local function seen(me)
	local d = me:pos() - link:pos()
	local want = math.deg(math.atan2(d.x, -d.z))
	return math.abs((want - link:facing() + 540) % 360 - 180) < 80
end
function on_start(me)
	wait_until(function() return me:near_link(230) end)
	wait_until(function() return not seen(me) and me:link_distance() > 150 end)
	wait(0.5)
	me:face(link:pos())
	me:sound("NA_SE_EN_REDEAD_AIM")
	while true do
		wait(0.3)
		if not seen(me) then me:face(link:pos()) end
	end
end
