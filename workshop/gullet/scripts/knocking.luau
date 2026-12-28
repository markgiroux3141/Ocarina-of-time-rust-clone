-- something on the other side of the boarded door, once Link has turned his back on it
function on_start(me)
	wait_until(function() return link:pos().y < -30 end)
	wait(1)
	for i = 1, 3 do
		me:sound("NA_SE_EV_STONE_BOUND")
		world.shake(2, 0.2)
		me:effect("dust")
		wait(0.7)
	end
	wait_until(function() return link:pos().y < -120 end)
	world.sound("NA_SE_EV_STONE_STATUE_OPEN")
	world.shake(3, 1.2)
end
