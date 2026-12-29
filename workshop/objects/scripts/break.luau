-- goes to pieces when it's struck. drops: what was in it; sound
function on_hit(me)
	me:sound(me.values.sound or "NA_SE_EV_WOODBOX_BREAK")
	local p = me:pos()
	for _, d in { vector.create(0, 8, 0), vector.create(9, 14, 5), vector.create(-8, 18, -5) } do me:effect("dust", p + d, 0.6) end
	me:show(false)
	if me.values.drops then me:drop(me.values.drops) end
	me:remove()
end
