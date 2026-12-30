-- The hoist's wheel. Somebody small walks in it (runs.luau): while his `on` is 1 it turns under him, and the load on its rope goes up, or down again.
-- `count`: how high the load hangs, in tenths; `on`: 1 while it's going up
function on_start(me)
	local v = me.values
	local h, a, up = v.low, 0, 1
	me:set("on", 1)
	me:set("count", math.floor(h * 10))
	local fast = 0
	while true do
		local goes = world.get(v.by .. ".on") == 1
		fast += ((goes and v.speed or 0) - fast) * 0.12
		if fast > 0.3 then
			a = (a + up * fast / 20) % 360
			h = h + up * math.rad(fast / 20) * v.drum
			if (h > v.high and up > 0) or (h < v.low and up < 0) then
				up = -up
				me:set("on", up > 0 and 1 or 0)
				fast = 0
				me:sound("NA_SE_EV_WOOD_BOUND")
			end
			me:set("count", math.floor(h * 10 + 0.5))
			me:tilt(a, 0)
			if me:near_link(420) then me:hum("NA_SE_EV_WOOD_GEAR") end
		end
		wait()
	end
end
