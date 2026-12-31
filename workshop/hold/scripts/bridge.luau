-- The missing piece of the trestle, pushed across once `of` is so
function on_start(me)
	local v, p = me.values, me:home()
	wait_until(function() return world.get(v.of) == 1 end)
	local to = vector.create(p.x, p.y, v.to)
	while me:step_to(to, 130, 0) > 1 do
		me:hum("NA_SE_EV_BRIDGE_OPEN")
		wait()
	end
	me:put(to)
	me:sound("NA_SE_EV_STONE_BOUND")
end
