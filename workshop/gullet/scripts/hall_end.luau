-- it wants Link to go on
function on_start(me)
	wait_until(function() return link:pos().z > 760 end)
	world.sound("NA_SE_EN_PO_LAUGH")
	wait_until(function() return link:pos().z > 1100 end)
	world.sound("NA_SE_EV_JABJAB_BREATHE")
	world.shake(2, 1)
end
