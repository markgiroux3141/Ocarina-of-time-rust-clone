-- the second time the bed is empty. It's in the corner by the door you want
function on_start(me)
	wait_until(function() return me:near_link(200) end)
	me:turn_to(link:pos(), 40)
	wait_until(function() return me:near_link(110) end)
	me:sound("NA_SE_EN_REDEAD_CRY")
	world.shake(5, 0.8)
	while true do
		me:face(link:pos())
		wait()
	end
end
