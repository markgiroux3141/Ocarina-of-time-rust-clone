-- The end of the rope that holds the great weight up. Only fire parts it. `on`: it's burnt.

local LONG = 220

function on_start(me)
	if world.is("rope.on") then
		me:remove()
	end
end

function on_hit(me, by)
	if by ~= "fire" or world.is("rope.on") then
		return
	end
	me:set("on", true)
	me:sound("NA_SE_EV_BURNING")
	for up = 30, LONG, 38 do
		me:effect("fire", me:pos() + vector.create(0, up, 0), 0.6)
		wait(0.1)
	end
	wait(0.3)
	me:show(false)
	me:sound("NA_SE_EV_BURN_OUT")
	wait(0.4)
	world.sound("NA_SE_IT_HOOKSHOT_CHAIN")
	world.shake(3, 0.8)
	wait(0.5)
	world.sound("NA_SE_SY_CORRECT_CHIME")
	me:remove()
end
