-- something that hangs, and sways more once Link has bumped into it
function on_start(me)
	local t, push = 0, 0
	while true do
		t += 0.05
		if me:link_distance() < 40 then push = 10 end
		push *= 0.97
		me:tilt(0, math.sin(t * 2) * (2 + push))
		wait()
	end
end
