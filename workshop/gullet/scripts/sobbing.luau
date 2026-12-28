-- cries in a corner, until it hears that somebody listens
function on_start(me)
	while true do
		while not me:near_link(190) do
			if me:link_distance() < 900 then me:sound("NA_SE_EN_PO_CRY") end
			wait(2.6)
		end
		me:play("object_rd/gGibdoRedeadIdleAnim")
		wait(1.6)
		me:turn_to(link:pos(), 60)
		wait(1.2)
		if me:near_link(230) then
			me:sound("NA_SE_EN_REDEAD_CRY")
			world.shake(4, 0.7)
		end
		wait_until(function() return me:link_distance() > 420 end)
		me:play("object_rd/gGibdoRedeadSobbingAnim")
		me:face(me:home() + (me:home() - link:pos()))
	end
end
