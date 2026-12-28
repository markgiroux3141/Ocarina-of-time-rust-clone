-- it struggles a little
function on_start(me)
	local t, kick = 0, 0
	while true do
		if me:link_distance() > 700 then
			wait(0.5)
		else
			t += 0.05
			if math.random() < 0.02 then
				kick = 8
				me:sound("NA_SE_EN_REDEAD_DAMAGE")
			end
			kick *= 0.94
			me:tilt(math.sin(t * 17) * kick * 0.5 + math.sin(t) * 1.5, math.cos(t * 13) * kick * 0.6)
			wait()
		end
	end
end
