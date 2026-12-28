-- turns, without a draught
function on_start(me)
	local a = 0
	while true do
		if me:link_distance() < 700 then
			a = (a + 1.1) % 360
			me:face(a)
			me:tilt(math.sin(a / 19) * 3, math.cos(a / 23) * 3)
			wait()
		else
			wait(0.5)
		end
	end
end
