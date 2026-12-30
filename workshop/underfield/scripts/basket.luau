-- a basket on a cable: asleep at the top until somebody up there wakes it, then it comes to whoever is at either end
function on_start(me)
	local v, top = me.values, me:home()
	local low = vector.create(v.x, v.y, v.z)
	local here, there = top, low
	local function waits_there()
		local d = link:pos() - there
		return math.abs(d.y) < 90 and vector.magnitude(vector.create(d.x, 0, d.z)) < 260
	end
	wait_until(function() return world.is(v.wakes) end)
	while true do
		local stood = 0
		while stood < 0.8 and not waits_there() do
			wait(0.1)
			stood = if me:link_on() then stood + 0.1 else 0
		end
		me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK_B")
		local way = there - here
		me:go_to(here + way * 0.05, 70)
		me:go_to(here + way * 0.93, 230)
		me:go_to(there, 80)
		me:sound("NA_SE_EV_WOODDOOR_OPEN")
		here, there = there, here
		wait_until(function() return not me:link_on() end)
	end
end
