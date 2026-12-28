function on_start(me)
	wait_until(function() return link:pos().y < -730 end)
	world.sound("NA_SE_EN_GANON_BREATH")
	world.sound("NA_SE_EN_REDEAD_CRY")
end
