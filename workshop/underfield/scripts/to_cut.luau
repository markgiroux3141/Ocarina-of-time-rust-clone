-- a rope to cut or a knot to shoot loose. by: what does it. What's left of it is another thing's, which waits for this one's `on` (falls.luau)
function on_start(me)
	wait_until(function() return me:get("on") == 1 end)
	me:show(false)
	me:remove()
end
function on_hit(me, by)
	if me:get("on") == 1 then return end
	local close = by == "sword" or by == "stick" or by == "boomerang"
	if me.values.by == "sword" and not close or me.values.by == "shot" and by ~= "slingshot" and by ~= "arrow" then return end
	me:sound("NA_SE_IT_SWORD_STRIKE")
	me:effect("dust", me:pos() + vector.create(0, me.values.up or 40, 0), 0.4)
	me:set("on", true)
end
