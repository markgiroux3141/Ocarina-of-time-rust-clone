-- a cradle. The empty-looking ones rock by themselves, and stop when Link is beside them
function on_start(me)
	local t, k = 0, me.values.alone == 1 and 1 or 0
	while true do
		local d = me:link_distance()
		if d > 700 then
			wait(0.5)
		else
			local want = me.values.alone
			if d < 75 then want = 1 - want end
			k += (want - k) * 0.03
			t += 0.13 * me.values.slow
			me:tilt(0, math.sin(t) * 13 * k)
			wait()
		end
	end
end
