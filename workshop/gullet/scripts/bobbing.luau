-- a platform on a chain over a wheel
function on_start(me)
	local home, v = me:home(), me.values
	local t = v.late
	while true do
		t += 0.05
		me:put(home + vector.create(0, math.sin(t / v.every * 2 * math.pi) * v.up, 0))
		if me:link_on() and math.random() < 0.02 then me:sound("NA_SE_EV_CHAIN_KEY_UNLOCK_B") end
		wait()
	end
end
