-- what's left of a rope that was pulled straight, hanging from where it's made fast: unseen until `after`, then it swings down from where the
-- rope went (`leans` degrees to its right) and comes to rest. quick: how fast it swings, more for a short one
function on_start(me)
	local v = me.values
	if world.is(v.after) then return end
	me:show(false)
	wait_until(function() return world.is(v.after) end)
	me:show(true)
	local a, w = math.rad(v.leans), 0
	for i = 1, 110 do
		w = (w - v.quick * math.sin(a)) * 0.955
		a += w
		me:tilt(0, math.deg(a))
		wait()
	end
	me:tilt(0, 0)
end
