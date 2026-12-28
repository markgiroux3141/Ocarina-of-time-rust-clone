-- one of the three knots that hold the curtain of hair. A sword goes through it
function on_hit(me, by)
	if world.get(("knot_%d.on"):format(me.values.of)) == 1 then return end
	me:set("on", true)
	me:sound("NA_SE_EN_REDEAD_DAMAGE")
	world.sound("NA_SE_EN_TWINROBA_DAMAGE_VOICE")
	world.shake(5, 0.8)
	me:drop("recovery_heart")
	me:remove()
end
function on_start(me) end
