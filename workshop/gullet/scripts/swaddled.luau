-- it's asleep. Mostly
function on_start(me)
	local kick, t = 0, 0
	while true do
		if me:link_distance() < 900 then
			t += 0.05
			if math.random() < 0.012 then
				kick = 9
				me:sound("NA_SE_EN_REDEAD_DAMAGE")
			end
			kick *= 0.92
			me:tilt(math.sin(t * 17) * kick, math.sin(t * 1.4) * 2 + math.cos(t * 23) * kick * 0.5)
			wait()
		else
			wait(0.5)
		end
	end
end
