-- mother is tall. She bends over the last cradle and cries, and gets up when somebody comes to see
function on_start(me)
	local s = 0.0105
	local tall = 1.35
	me:scale(vector.create(s, s * tall, s))
	while not me:near_link(170) do
		if me:link_distance() < 600 then me:sound("NA_SE_EN_PO_CRY") end
		wait(2.8)
	end
	wait(0.6)
	me:play("object_rd/gGibdoRedeadIdleAnim")
	for i = 1, 24 do
		tall += 0.035
		me:scale(vector.create(s, s * tall, s))
		wait()
	end
	me:sound("NA_SE_EN_REDEAD_AIM")
	me:turn_to(link:pos(), 45)
	wait(1)
	me:sound("NA_SE_EN_REDEAD_CRY")
	world.shake(5, 1)
	while true do
		me:face(link:pos())
		if me:near_link(58) then
			me:sound("NA_SE_EN_REDEAD_ATTACK")
			link:hurt(0.5)
			wait(2)
		end
		wait()
	end
end
