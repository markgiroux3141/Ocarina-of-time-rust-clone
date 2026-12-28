-- the whole place breathes
function on_start(me)
	while true do
		wait_until(function() local z = link:pos().z return z > 3380 and z < 4190 end)
		world.sound("NA_SE_EV_JABJAB_BREATHE")
		world.shake(1, 1.2)
		wait(4.5)
	end
end
