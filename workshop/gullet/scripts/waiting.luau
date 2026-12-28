-- the second time round, someone stands at the door they boarded up
function on_start(me)
	me:face(0)
	wait(3)
	me:sound("NA_SE_EN_PO_CRY")
	wait_until(function() return link:pos().y < -20 end)
	me:play("object_rd/gGibdoRedeadIdleAnim")
	me:face(180)
end
