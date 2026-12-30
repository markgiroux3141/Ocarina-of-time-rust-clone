-- the rope that held the bridge, once it's cut: it hangs on it and goes down with it
function on_start(me)
	local v = me.values
	me:show(world.is(v.after))
	wait_until(function() return world.is(v.after) end)
	me:show(true)
	while true do
		me:tilt(-(world.get(v.on .. ".count") or 0) / 10)
		wait()
	end
end
