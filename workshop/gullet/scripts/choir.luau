-- the nave wakes up as Link walks into it
function on_start(me)
	wait_until(function() return link:pos().z > 2660 end)
	world.sound("NA_SE_EN_GANON_BREATH")
	world.shake(2, 1.5)
	wait_until(function() return link:pos().z > 3040 end)
	world.sound("NA_SE_EN_REDEAD_CRY")
	world.shake(6, 1.4)
	wait_until(function() return link:pos().z > 3290 end)
	world.sound("NA_SE_EN_DEADHAND_LAUGH")
end
