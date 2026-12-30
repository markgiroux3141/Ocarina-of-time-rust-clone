-- a ladder of threads, rolled up under the edge. The knot that holds it (`knot`) lets go when it's struck
function on_start(me)
	local home = me:home()
	if me:get("on") ~= 1 then
		me:scale(vector.create(1, 0.08, 1))
		wait_until(function() return world.is(me.values.falls) end)
		world.sound("NA_SE_SY_CORRECT_CHIME")
		local k, fast = 0.08, 0
		while k < 1 do
			fast += 0.008
			k += fast
			if k > 1 and fast > 0.03 then k, fast = 1 - (k - 1), -fast * 0.35 end
			me:scale(vector.create(1, math.min(k, 1), 1))
			wait()
			if fast < 0 and fast > -0.004 or (k > 0.99 and math.abs(fast) < 0.02) then break end
		end
		me:sound("NA_SE_EV_STONE_BOUND")
		me:set("on", true)
	end
	me:scale(1)
	me:put(home)
end
