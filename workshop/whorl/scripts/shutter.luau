-- a lid that's down in the ground, and comes up behind Link while `shuts` holds
function on_start(me)
	local v, home = me.values, me:home()
	local low = home - vector.create(0, v.down, 0)
	local up = 0
	me:put(low)
	me:show(false)
	while true do
		local to = world.is(v.shuts) and 1 or 0
		if up ~= to then
			if up == 0 then
				me:show(true)
				world.sound("NA_SE_EV_STONE_BOUND")
			end
			up = math.clamp(up + (to > up and 0.07 or -0.03), 0, 1)
			local s = up * up * (3 - 2 * up)
			me:hum("NA_SE_EV_ROCK_SLIDE")
			me:put(low + (home - low) * s)
			me:tilt(0, 200 * s)
			if up == 0 then me:show(false) end
		end
		wait()
	end
end
