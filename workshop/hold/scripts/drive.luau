-- What holds one of the three wheels at the ends of the mine: struck, it lets go of it for good (the wheel is a thing of its own, great.luau)
function on_hit(me)
	if me:get("on") == 1 then return end
	me:sound("NA_SE_EV_STONE_BOUND")
	me:effect("sparks", me:pos() + vector.create(0, 74, 0))
	me:set("on", true)
	world.shake(3, 0.6)
	wait(0.5)
	world.sound("NA_SE_SY_CORRECT_CHIME")
end
