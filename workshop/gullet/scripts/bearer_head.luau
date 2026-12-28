-- a bearer's head. It never moves while anybody looks. But it has always moved
local function seen(me)
	local d = me:pos() - link:pos()
	local want = math.deg(math.atan2(d.x, -d.z))
	return math.abs((want - link:facing() + 540) % 360 - 180) < 70
end
function on_start(me)
	local at = 0
	while true do
		wait(0.3)
		local d = link:pos() - me:pos()
		if d.z < 60 and d.z > -900 and not seen(me) then
			local to = math.clamp(math.deg(math.atan2(d.x, -d.z)), -me.values.most, me.values.most)
			if math.abs(to - at) > 8 then
				at = to
				me:face(at)
				if me:link_distance() < 600 then me:sound("NA_SE_EV_STONE_BOUND") end
			end
		end
	end
end
