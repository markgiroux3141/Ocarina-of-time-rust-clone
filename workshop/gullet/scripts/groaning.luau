-- what it costs them: dust out of the beam, and now and then a sound
function on_start(me)
	wait(me.values.late)
	while true do
		if me:link_distance() < 900 then
			for _, x in { -110, 110 } do
				me:effect("dust", me:pos() + vector.create(x + math.random(-30, 30), 40, -60), 0.5)
			end
			if math.random() < 0.5 then
				me:sound(math.random() < 0.5 and "NA_SE_EN_MGANON_UNARI" or "NA_SE_EN_REDEAD_AIM")
				world.shake(2, 0.5)
			end
		end
		wait(7 + math.random() * 7)
	end
end
