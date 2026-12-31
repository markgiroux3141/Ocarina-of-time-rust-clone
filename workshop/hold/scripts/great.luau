-- A wheel that turns once what it belongs to does. `of`: that; `most`: degrees an update, when it's going
function on_start(me)
	local v = me.values
	local most = v.most or 2.4
	wait_until(function() return world.get(v.of) == 1 end)
	local a, s = 0, 0
	while true do
		s = math.min(s + most / 40, most)
		a = (a + s) % 360
		me:tilt(0, a)
		wait()
	end
end
